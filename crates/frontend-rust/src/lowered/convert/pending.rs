//! Native bodies in function order. The frontend can finish each set
//! of vectors as soon as the procedure has its ABI. Symbol spelling,
//! liveness and the parameter types of forward calls settle later.
use super::Encoder;
use super::body::Scratch;
use super::values::{self, Ctx};
use crate::lowered::places::{Log, Places};
use crate::lowered::refs::Ref;
use crate::lowered::{CallAbi, CallSite, FnAbi, Function, ObjAbi, ParamFact, Program, Sym, Ty};
use std::ops::Range;
use urc_common::compat::owned::Owned;
use urc_common::compat::threads::Threads;
use urc_common::in_order::in_order;
use urc_lowir::lowir_assembly_builder_h::asm_model_h::FunctionUnwind;
use urc_lowir::lowir_assembly_functions_cpp::retain_assembly_function;
use urc_lowir::lowir_assembly_h::AssemblyGlobal;
use urc_lowir::lowir_builder_h::{BodyParts, build_owned_body};
use urc_lowir::lowir_instruction_h::kNoId as NO_ID;
use urc_lowir::lowir_program_h::FunctionBody;
use urc_lowir::lowir_types_h::ValueKind;

/// The only uses requiring information about the unit. Their order
/// determines the order of first mentions, as in the public reader.
pub(super) enum Patch {
    Field(u32, u8, Ref),
    Pool(u32, Ref),
    Call(u32, Sym),
    Signature(u32, u32),
}

/// Only the indirect signature survives. The call's operands and
/// variadic argument facts are already in the shared body.
struct Signature {
    params: Range<u32>,
    abi: FnAbi,
    noreturn: bool,
}

pub(super) struct BodyWriter<'a> {
    pub p: &'a Program,
    pub body: &'a mut Scratch,
    pub patches: &'a mut Vec<Patch>,
    signatures: &'a mut Vec<Signature>,
}

impl BodyWriter<'_> {
    pub(super) fn indirect(&mut self, at: u32, site: CallSite, abi: Option<CallAbi>) {
        let count = abi.map_or(site.count, |a| a.fixed);
        let id = self.signatures.len() as u32;
        self.signatures.push(Signature {
            params: site.sig..site.sig + count,
            abi: FnAbi {
                objs: abi.map_or(0, |a| a.objs),
                ret: abi.and_then(|a| a.ret),
                style: abi.map_or_else(Default::default, |a| a.style),
            },
            noreturn: site.noreturn,
        });
        self.patches.push(Patch::Signature(at, id));
    }
}

struct Ready {
    index: usize,
    blocks: u32,
    parts: BodyParts,
    patches: Range<usize>,
    /// Where its code is in the source, with the instructions of the runs
    /// counted in `parts`.
    places: Option<Box<Places>>,
}

/// A procedure lowered apart from its unit: its header, the tables that
/// outlive its body and the finished body, all counted from its own first.
#[derive(Default)]
pub(crate) struct Piece {
    functions: Vec<Function>,
    types: Vec<Ty>,
    abi_objs: Vec<ObjAbi>,
    fn_abis: Vec<FnAbi>,
    param_facts: Vec<(u32, ParamFact)>,
    boundaries: Vec<(Sym, u8)>,
    bodies: Vec<Ready>,
    patches: Vec<Patch>,
    signatures: Vec<Signature>,
}

/// One set of temporary numbering tables for the whole lowering pass.
/// Patches and signatures are flat to avoid allocating them per function.
#[derive(Default)]
pub(crate) struct Bodies {
    scratch: Scratch,
    first: usize,
    functions: Vec<Ready>,
    modules: Vec<Ready>,
    patches: Vec<Patch>,
    signatures: Vec<Signature>,
}

impl Bodies {
    /// Takes what is left of the function bodies out of `p`.
    pub(crate) fn take(p: &mut Program) -> Self {
        let mut bodies = match p.native.take() {
            Some(bodies) => *bodies,
            None => {
                // A simultaneous text request kept the function records
                // until the listing was written. Use the same writer.
                let mut bodies = Self::default();
                bodies.collect(p);
                bodies
            }
        };
        bodies.scratch = Scratch::default();
        bodies
    }

    /// A source core may omit unsupported procedures and their users.
    /// Every symbol reference already has exactly one pending binding.
    pub(crate) fn references(&self, uses: &mut Vec<(Ref, u32)>) {
        for ready in &self.functions {
            for patch in &self.patches[ready.patches.clone()] {
                let name = match *patch {
                    Patch::Field(_, _, name) | Patch::Pool(_, name) => name,
                    Patch::Call(_, sym) => Ref::Sym(sym),
                    Patch::Signature(..) => continue,
                };
                uses.push((name, ready.index as u32));
            }
        }
    }

    fn collect(&mut self, p: &Program) {
        let mut writer = BodyWriter {
            p,
            body: &mut self.scratch,
            patches: &mut self.patches,
            signatures: &mut self.signatures,
        };
        for (index, &global) in p
            .assembly_globals
            .iter()
            .enumerate()
            .skip(self.modules.len())
        {
            let first = writer.patches.len();
            let parts = writer.assembly(global, None);
            self.modules.push(Ready {
                index,
                blocks: 0,
                parts,
                patches: first..writer.patches.len(),
                places: None,
            });
        }
        let made = p.places.as_ref().map(|log| &log.made);
        for index in self.first..p.functions.len() {
            let f = &p.functions[index];
            let first = writer.patches.len();
            let places = made.and_then(|made| {
                let at = made.binary_search_by_key(&(index as u32), |&(index, _)| index);
                Some(&*made[at.ok()?].1)
            });
            let (blocks, parts) = if !f.declare {
                writer.body(f, places)
            } else if let Some(&u) = p.assembly_functions.get(&(index as u32)) {
                (1, writer.assembly(u, Some(f.param_count)))
            } else {
                continue;
            };
            self.functions.push(Ready {
                index,
                blocks,
                parts,
                patches: first..writer.patches.len(),
                places: None,
            });
        }
        self.first = p.functions.len();
    }

    /// Gives the finished functions the places noted for them.
    fn place(&mut self, log: &mut Log) {
        for (index, places) in log.made.drain(..) {
            let found = (self.functions).binary_search_by_key(&(index as usize), |f| f.index);
            if let Ok(at) = found {
                self.functions[at].places = Some(places);
            }
        }
    }

    /// The number of each function that has a body, and what is known of its
    /// places.
    pub(crate) fn placed(&self) -> impl Iterator<Item = (usize, Option<&Places>)> {
        let functions = self.functions.iter();
        functions.map(|f| (f.index, f.places.as_deref()))
    }
}

impl Program {
    /// At a procedure boundary all block, instruction and call indices
    /// are local to the completed work. The signature and data tables
    /// remain readable until the unit's headers and metadata are final.
    pub(crate) fn finish_bodies(&mut self) {
        let Some(mut native) = self.native.take() else {
            return;
        };
        let start = native.first;
        native.collect(self);
        if let Some(log) = &mut self.places {
            native.place(log);
        }
        // Slot types follow the parameters and any indirect signatures.
        // Reuse a trailing run without moving any signature indices.
        if let Some(f) = self.functions[start..].last()
            && !f.declare
            && (f.slots + f.slot_count) as usize == self.types.len()
        {
            self.types.truncate(f.slots as usize);
        }
        self.native = Some(native);
        self.insts.clear();
        self.blocks.clear();
        self.args.clear();
        self.calls.clear();
        self.objs.clear();
        self.lits.clear();
        self.atomics.clear();
        self.call_abis.clear();
        self.tails.clear();
    }
}

impl Program {
    /// Takes the one procedure this program holds, finished, and leaves the
    /// program empty for the next.
    pub(crate) fn take_piece(&mut self) -> Piece {
        self.finish_bodies();
        let mut piece = Piece {
            functions: std::mem::take(&mut self.functions),
            types: self.types.clone(),
            abi_objs: std::mem::take(&mut self.abi_objs),
            fn_abis: std::mem::take(&mut self.fn_abis),
            param_facts: std::mem::take(&mut self.param_facts),
            boundaries: self.boundaries.drain().collect(),
            ..Piece::default()
        };
        self.types.clear();
        if let Some(native) = &mut self.native {
            native.first = 0;
            piece.bodies = std::mem::take(&mut native.functions);
            piece.patches = std::mem::take(&mut native.patches);
            piece.signatures = std::mem::take(&mut native.signatures);
        }
        piece
    }

    /// Adds `piece` as if its procedure had been lowered here. `name` gives
    /// what each name in its body stands for.
    pub(crate) fn add_piece(&mut self, piece: Piece, name: impl Fn(Ref) -> Ref) {
        let Some(native) = &mut self.native else {
            unreachable!("only finished bodies are lowered apart");
        };
        let types = self.types.len() as u32;
        let objs = self.abi_objs.len() as u32;
        let abis = self.fn_abis.len() as u32;
        let first = self.functions.len();
        self.types.extend(piece.types);
        self.abi_objs.extend(piece.abi_objs);
        let moved = |abi: FnAbi| FnAbi {
            objs: abi.objs + objs,
            ..abi
        };
        self.fn_abis.extend(piece.fn_abis.into_iter().map(moved));
        let facts = piece.param_facts.into_iter();
        self.param_facts
            .extend(facts.map(|(at, fact)| (at + types, fact)));
        self.boundaries.extend(piece.boundaries);
        self.functions
            .extend(piece.functions.into_iter().map(|f| Function {
                params: f.params + types,
                slots: f.slots + types,
                abi: match f.abi {
                    u32::MAX => u32::MAX,
                    abi => abi + abis,
                },
                ..f
            }));
        let (patches, signatures) = (native.patches.len(), native.signatures.len() as u32);
        let bound = piece.patches.into_iter().map(|patch| match patch {
            Patch::Field(at, lane, of) => Patch::Field(at, lane, name(of)),
            Patch::Pool(at, of) => Patch::Pool(at, name(of)),
            Patch::Call(at, callee) => match name(Ref::Sym(callee)) {
                Ref::Sym(callee) => Patch::Call(at, callee),
                Ref::Data(_) => unreachable!("a call of a procedure"),
            },
            Patch::Signature(at, id) => Patch::Signature(at, id + signatures),
        });
        native.patches.extend(bound);
        let bodies = piece.signatures.into_iter().map(|s| Signature {
            params: s.params.start + types..s.params.end + types,
            abi: moved(s.abi),
            ..s
        });
        native.signatures.extend(bodies);
        native
            .functions
            .extend(piece.bodies.into_iter().map(|ready| Ready {
                index: ready.index + first,
                patches: ready.patches.start + patches..ready.patches.end + patches,
                ..ready
            }));
        native.first = self.functions.len();
    }

    /// Forgets the unfinished procedure of a program that holds no other.
    pub(crate) fn drop_piece(&mut self) {
        let native = self.native.is_some().then(Box::default);
        *self = Program {
            platform: self.platform,
            symbols: std::mem::take(&mut self.symbols),
            object_view: self.object_view,
            places: (self.places.as_ref()).map(|log| Box::new(Log::new(log.detail))),
            native,
            ..Program::default()
        };
    }
}

impl Encoder<'_, '_, '_> {
    /// Apply just the sparse uses. IDs are allocated after filtering and
    /// in the same order as a reader encounters the surviving definitions.
    fn bind(
        &mut self,
        ready: &mut Ready,
        patches: &[Patch],
        signatures: &[Signature],
    ) -> Result<BodyParts, String> {
        let parts = &mut ready.parts;
        for patch in &patches[ready.patches.clone()] {
            match *patch {
                Patch::Field(at, lane, name) => {
                    parts.instructions[at as usize].ops[lane as usize].index =
                        self.reference(name)?;
                }
                Patch::Pool(at, name) => {
                    parts.operands[at as usize].index = self.reference(name)?;
                }
                Patch::Call(at, callee) => {
                    parts.instructions[at as usize].ops[0].index = self.symbol(callee)?;
                    let params = self.callee_params(callee)?;
                    arguments(parts, at, params);
                }
                Patch::Signature(at, id) => {
                    let Signature {
                        params,
                        abi,
                        noreturn,
                    } = &signatures[id as usize];
                    let stated = (params.start, params.end - params.start);
                    let params = &self.p.types[params.start as usize..params.end as usize];
                    arguments(parts, at, params);
                    let inst = &mut parts.instructions[at as usize];
                    let facts = (abi.style, *noreturn, abi.ret);
                    let first = self.parameters(params, abi.objs)?;
                    self.param_facts(first, stated);
                    let signature = self.signature(first, inst.r#type, facts, 0)?;
                    inst.immediate = i64::from(signature);
                }
            }
        }
        Ok(std::mem::take(parts))
    }

    fn reference(&mut self, name: Ref) -> Result<u32, String> {
        match name {
            Ref::Data(id) => self.datum(id),
            Ref::Sym(sym) => self.symbol(sym),
        }
    }

    pub(super) fn definitions(&mut self, bodies: Bodies, threads: Threads) -> Result<(), String> {
        let Bodies {
            functions,
            modules,
            patches,
            signatures,
            ..
        } = bodies;
        let mut functions = functions.into_iter().peekable();
        let p = self.p;
        let par_threads = threads.for_load(p.functions.len(), 256);
        if par_threads == Threads::ONE {
            for (at, function) in p.functions.iter().enumerate() {
                let body = functions.next_if(|body| body.index == at);
                if p.dead_functions.contains_key(&(at as u32)) {
                    continue;
                }
                let symbol = self.function(function)?;
                if let Some(mut ready) = body {
                    let blocks = ready.blocks;
                    let mut parts = self.bind(&mut ready, &patches, &signatures)?;
                    let places = ready.places.as_deref();
                    self.locate(symbol, function.sym, places, &mut parts)?;
                    self.commit(symbol, blocks, parts)?;
                    if function.declare {
                        retain_assembly_function(&mut self.program, symbol, FunctionUnwind::None)
                            .map_err(super::memory)?;
                    }
                }
            }
        } else {
            let mut pending: Vec<(u32, usize, u32, u32, bool)> = Vec::new();
            let mut all_parts: Vec<BodyParts> = Vec::new();
            for (at, function) in p.functions.iter().enumerate() {
                let body = functions.next_if(|body| body.index == at);
                if p.dead_functions.contains_key(&(at as u32)) {
                    continue;
                }
                let symbol = self.function(function)?;
                if let Some(mut ready) = body {
                    let blocks = ready.blocks;
                    let mut parts = self.bind(&mut ready, &patches, &signatures)?;
                    let places = ready.places.as_deref();
                    self.locate(symbol, function.sym, places, &mut parts)?;
                    let detail = self.program.symbols[symbol as usize].detail as usize;
                    let signature = self.program.functions[detail].signature;
                    pending.push((symbol, detail, signature, blocks, function.declare));
                    all_parts.push(parts);
                }
            }
            struct PendingBody {
                symbol: u32,
                detail: usize,
                signature: u32,
                blocks: u32,
                declare: bool,
                parts: BodyParts,
            }
            const CHUNK: usize = 64;
            let mut chunks: Vec<Vec<PendingBody>> =
                Vec::with_capacity(pending.len().div_ceil(CHUNK));
            let mut p_iter = pending.into_iter().zip(all_parts);
            loop {
                let mut batch = Vec::with_capacity(CHUNK);
                for ((symbol, detail, signature, blocks, declare), parts) in
                    p_iter.by_ref().take(CHUNK)
                {
                    batch.push(PendingBody {
                        symbol,
                        detail,
                        signature,
                        blocks,
                        declare,
                        parts,
                    });
                }
                if batch.is_empty() {
                    break;
                }
                chunks.push(batch);
            }
            let chunk_slots: Vec<std::sync::Mutex<Vec<PendingBody>>> =
                chunks.into_iter().map(std::sync::Mutex::new).collect();
            let shared_prog = &self.program;
            type BuiltItem = (u32, usize, bool, Result<Owned<FunctionBody>, String>);
            let mut built_bodies: Vec<(u32, usize, bool, Owned<FunctionBody>)> =
                Vec::with_capacity(chunk_slots.len() * CHUNK);
            in_order(
                par_threads,
                chunk_slots.len(),
                || (),
                |_, idx, out: &mut Vec<BuiltItem>| {
                    out.clear();
                    let batch = {
                        let mut guard = chunk_slots[idx]
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        std::mem::take(&mut *guard)
                    };
                    for item in batch {
                        let res = if item.parts.layout.len() as u32 != item.blocks
                            || item.parts.layout.contains(&NO_ID)
                        {
                            Err(String::from("a block of the body has no place"))
                        } else {
                            match build_owned_body(shared_prog, item.signature, item.parts) {
                                Ok(Ok(body)) => Ok(body),
                                Ok(Err(msg)) => Err(msg.to_string_lossy().into_owned()),
                                Err(err) => Err(super::memory(err)),
                            }
                        };
                        out.push((item.symbol, item.detail, item.declare, res));
                    }
                },
                |_, out| {
                    for (symbol, detail, declare, res) in out.drain(..) {
                        built_bodies.push((symbol, detail, declare, res?));
                    }
                    Ok::<(), String>(())
                },
            )?;
            for (symbol, detail, declare, body) in built_bodies {
                self.program.functions[detail].body.reset(Some(body));
                if declare {
                    retain_assembly_function(&mut self.program, symbol, FunctionUnwind::None)
                        .map_err(super::memory)?;
                }
            }
        }
        for mut module in modules {
            let definition = p.assembly_globals[module.index].asm;
            let parts = self.bind(&mut module, &patches, &signatures)?;
            let Some(assembly) = self.program.assembly.get_mut() else {
                return Err(String::from("module assembly names no template"));
            };
            assembly.globals.push(AssemblyGlobal {
                definition,
                arguments: parts.operands,
                literals: parts.literals,
            });
        }
        Ok(())
    }
}

/// A call literal is read wide, then converted according to the callee's
/// parameter type. A forward call need not know that type when it is built.
fn arguments(parts: &mut BodyParts, at: u32, params: &[Ty]) {
    let call = &parts.instructions[at as usize];
    let first = call.extra_first as usize;
    let operands = &mut parts.operands[first..first + call.extra_count as usize];
    for (arg, &param) in operands.iter_mut().zip(params) {
        if matches!(param, Ty::F32 | Ty::F64)
            && matches!(arg.kind, ValueKind::Integer | ValueKind::Float)
        {
            let bits = &mut parts.literals[arg.index as usize];
            let read = (arg.kind, arg.float_kind, *bits);
            (arg.kind, arg.float_kind, *bits) = values::float_argument(read, Ctx::of(param));
        }
    }
}
