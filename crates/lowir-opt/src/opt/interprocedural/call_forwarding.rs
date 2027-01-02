use super::call_graph_h::*;
use super::function_ir_cpp::literal_value_in;
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::loops_cpp::locate;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::optimizer_h::OptimizerStats;
use super::scalar_fold_h::*;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::indexed::{DenseSlice, IndexSpace};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::owned::Owned;
use crate::compat::threads::Threads;
use crate::compat::{BadAlloc, vector};
use crate::in_order::{in_order_weighted, map_each};
use std::mem;
use std::sync::{Mutex, PoisonError};

/// The functions that keep one thread busy much longer than it takes to
/// wake a worker in the persistent pool.
const THREAD_LOAD: usize = 256;

/// Functions per DAG level bucket needed to dispatch a level in parallel.
const LEVEL_LOAD: usize = 64;

// Initialized stand-ins for C++ indeterminate scratch; seen/value.is_literal()
// guard every observable read of these fields, just as in the source.
const EMPTY: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};
#[repr(C)]
#[derive(Clone, Copy)]
struct Agreement {
    seen: bool,
    varies: bool,
    value: Value,
    constant: Constant,
}
const UNSEEN: Agreement = Agreement {
    seen: false,
    varies: false,
    value: Value {
        reserved: 0,
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        index: 0,
    },
    constant: EMPTY,
};
#[repr(C)]
#[derive(Clone, Copy)]
struct Site {
    caller: u32,
    inst: InstId,
}
const _: () = assert!(mem::size_of::<Agreement>() == 40);
const _: () = assert!(mem::size_of::<Site>() == 8);

struct Specializer<'a> {
    program: &'a mut Program,
    graph: &'a CallGraph,
    ok: Vec<u8>,
    agree: Vec<Vec<Agreement>>,
    sites: Vec<Vec<Site>>,
}
impl Drop for Specializer<'_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.sites));
        drop(mem::take(&mut self.agree));
        drop(mem::take(&mut self.ok));
    }
}
impl<'a> Specializer<'a> {
    fn new(program: &'a mut Program, graph: &'a CallGraph) -> Self {
        Self {
            program,
            graph,
            ok: Vec::new(),
            agree: Vec::new(),
            sites: Vec::new(),
        }
    }
    // body_of as a reference, for the callers that only read it.
    fn body_ref(&self, f: u32) -> &FunctionBody {
        self.program.functions
            [self.program.symbols[self.graph.functions[f as usize] as usize].detail as usize]
            .body
            .get()
            .expect("a call graph function has a body")
    }
    fn signature_of(&self, f: u32) -> &Signature {
        &self.program.signatures[self.program.functions
            [self.program.symbols[self.graph.functions[f as usize] as usize].detail as usize]
            .signature as usize]
    }
    fn candidate(&self, f: u32) -> bool {
        let symbol = &self.program.symbols[self.graph.functions[f as usize] as usize];
        let sig = self.signature_of(f);
        symbol.metadata.facts.binding == SBM_INTERNAL
            && self.graph.observed[f as usize] == 0
            && self.graph.calls_in[f as usize] > 0
            && self.graph.recursive[f as usize] == 0
            && self.body_ref(f).code_labels.is_empty()
            && sig.boundary.arity == CAM_FIXED
            && sig.parameter_count > 0
    }
    fn record(&mut self, g: u32) -> Result<(), BadAlloc> {
        let program: &Program = self.program;
        let graph = self.graph;
        let body = program.functions
            [program.symbols[graph.functions[g as usize] as usize].detail as usize]
            .body
            .get()
            .expect("a call graph function has a body");
        let instructions = InstructionWindow::new(body);
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while let Some(inst) = instructions.link(i) {
                let next = inst.next;
                if inst.op != Opcode::Call || !inst.ops[0].is(ValueKind::Symbol) {
                    i = next;
                    continue;
                }
                let f = graph.function_of(inst.ops[0].index);
                if f == kNoId || self.ok[f as usize] == 0 {
                    i = next;
                    continue;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut self.sites[f as usize],
                    Site { caller: g, inst: i },
                ));
                let sig = program.signatures[program.functions
                    [program.symbols[graph.functions[f as usize] as usize].detail as usize]
                    .signature as usize];
                if (inst.flags & IF_SIGNATURE.0) != 0 || inst.extra_count != sig.parameter_count {
                    self.ok[f as usize] = 0;
                    i = next;
                    continue;
                }
                for p in 0..sig.parameter_count {
                    let a = &mut self.agree[f as usize][p as usize];
                    if a.varies {
                        continue;
                    }
                    let v = body.operands[inst.extra_first.wrapping_add(p) as usize];
                    let r#type =
                        program.parameters[sig.first_parameter as usize + p as usize].r#type;
                    let mut c = EMPTY;
                    let literal = literal_constant(body, v, &mut c) && !r#type.is_object();
                    if !literal && !v.is(ValueKind::Symbol) {
                        a.varies = true;
                        continue;
                    }
                    if !a.seen {
                        a.seen = true;
                        a.value = v;
                        a.constant = c;
                        continue;
                    }
                    let same = if literal {
                        a.value.is_literal() && same_constant(r#type, &a.constant, &c)
                    } else {
                        a.value == v
                    };
                    a.varies = a.varies || !same;
                }
                i = next;
            }
        }
        Ok(())
    }
    fn substitute(&mut self, f: u32) -> Result<u32, BadAlloc> {
        let detail =
            self.program.symbols[self.graph.functions[f as usize] as usize].detail as usize;
        let body = self.program.functions[detail]
            .body
            .get_mut()
            .expect("a call graph function has a body");
        let a = &self.agree[f as usize];
        if !a.iter().any(|arg| arg.seen && !arg.varies) {
            return Ok(0);
        }
        let mut made = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut made, a.len(), Value::none()));
        let mut replaced = 0u32;
        crate::compat::cpp_try!(IndexSpace::with2(
            body.blocks.len(),
            body.instructions.len(),
            |blk_sp, inst_sp| -> Result<(), BadAlloc> {
                let blocks = blk_sp.slice(&body.blocks);
                let mut instructions = inst_sp.slice_mut(&mut body.instructions);
                let operands = &mut body.operands;
                let literals = &mut body.literals;
                for &b in &body.layout {
                    let mut i = blocks[blk_sp.expect(b)].first;
                    while let Some(id) = inst_sp.next_link(i) {
                        let inst = &mut instructions[id];
                        let mut position = 0u32;
                        let opcode = inst.op;
                        let next = inst.next;
                        let called = for_each_operand_mut(operands, inst, |v| {
                            let callee = opcode == Opcode::Call && {
                                let old = position;
                                position = position.wrapping_add(1);
                                old == 0
                            };
                            let original = *v;
                            if !original.is(ValueKind::Temp) || original.index as usize >= a.len() {
                                return Ok(());
                            }
                            let p = &a[original.index as usize];
                            if !p.seen || p.varies || (callee && p.value.is_literal()) {
                                return Ok(());
                            }
                            let value = &mut made[original.index as usize];
                            if value.is(ValueKind::None) {
                                *value = if p.value.is_literal() {
                                    crate::compat::cpp_try!(literal_value_in(
                                        literals,
                                        p.constant.kind,
                                        p.constant.float_kind,
                                        p.constant.bits,
                                    ))
                                } else {
                                    p.value
                                };
                            }
                            *v = *value;
                            replaced = replaced.wrapping_add(1);
                            Ok::<(), BadAlloc>(())
                        });
                        crate::compat::cpp_try!(called);
                        i = next;
                    }
                }
                Ok(())
            },
        ));
        Ok(replaced)
    }
    fn remove_parameters(
        &mut self,
        f: u32,
        removed: &[u8],
        changed_callers: &mut [Option<Exposed>],
    ) -> Result<(), BadAlloc> {
        let detail =
            self.program.symbols[self.graph.functions[f as usize] as usize].detail as usize;
        let mut sig = self.program.signatures[self.program.functions[detail].signature as usize];
        let count = sig.parameter_count;
        let mut kept = Vec::new();
        for p in 0..count {
            if removed[p as usize] == 0 {
                crate::compat::cpp_try!(vector::push(
                    &mut kept,
                    self.program.parameters[sig.first_parameter as usize + p as usize],
                ));
            }
        }
        sig.first_parameter = self.program.parameters.len() as u32;
        sig.parameter_count = kept.len() as u32;
        crate::compat::cpp_try!(vector::insert_copy(
            self.program.parameters.as_mut_vec(),
            &kept
        ));
        self.program.functions[detail].signature =
            crate::compat::cpp_try!(self.program.add_signature(&sig));
        let body = self.program.functions[detail]
            .body
            .get_mut()
            .expect("a call graph function has a body");
        let mut map = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut map, body.temps.len(), kNoId));
        let mut temps = Vec::new();
        let mut t = 0u32;
        while (t as usize) < body.temps.len() {
            if t < count && removed[t as usize] != 0 {
                t = t.wrapping_add(1);
                continue;
            }
            map[t as usize] = temps.len() as TempId;
            crate::compat::cpp_try!(vector::push(&mut temps, body.temps[t as usize],));
            t = t.wrapping_add(1);
        }
        mem::swap(&mut body.temps, &mut temps);
        body.parameter_count = sig.parameter_count;
        for at in 0..body.layout.len() {
            let b = body.layout[at];
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                if inst.result != kNoId {
                    inst.result = map[inst.result as usize];
                }
                let called = for_each_operand_mut(&mut body.operands, inst, |v| {
                    if v.is(ValueKind::Temp) {
                        v.index = map[v.index as usize];
                    }
                    Ok::<(), BadAlloc>(())
                });
                crate::compat::cpp_try!(called);
                i = body.instructions[i as usize].next;
            }
        }
        let symbol = self.graph.functions[f as usize];
        let called = compact_body(self.program.debug.get_mut(), symbol, body);
        crate::compat::cpp_try!(called);
        for site in &self.sites[f as usize] {
            let caller_detail = self.program.symbols
                [self.graph.functions[site.caller as usize] as usize]
                .detail as usize;
            let cb = self.program.functions[caller_detail]
                .body
                .get_mut()
                .expect("a call graph function has a body");
            let inst = cb.instructions[site.inst as usize];
            if inst.op != Opcode::Call
                || !inst.ops[0].is(ValueKind::Symbol)
                || inst.ops[0].index != symbol
            {
                continue;
            }
            let mut out = 0u32;
            for p in 0..count {
                let val = cb.operands[inst.extra_first.wrapping_add(p) as usize];
                if removed[p as usize] == 0 {
                    cb.operands[inst.extra_first.wrapping_add(out) as usize] = val;
                    out = out.wrapping_add(1);
                } else if val.is(ValueKind::Slot)
                    || (val.is(ValueKind::Temp) && val.index >= cb.parameter_count)
                {
                    // Only local computations and slots can become dead
                    // when a call drops an argument.
                    let lost = match locate(cb, val).root.is(ValueKind::Slot) {
                        true => Exposed::Slots,
                        false => Exposed::DeadCode,
                    };
                    let known = &mut changed_callers[site.caller as usize];
                    *known = (*known).max(Some(lost));
                }
            }
            cb.instructions[site.inst as usize].extra_count = out;
        }
        // temps (the old buffer) and map must survive the caller edits.
        Ok(())
    }
}

mod packed;

/// What a change of a function's parameters or calls gives the passes to do
/// there.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Exposed {
    /// A call lost an argument, whose computation may be dead.
    DeadCode,
    /// So may a slot be, or its address no longer known elsewhere.
    Slots,
    /// Parameters have a known value.
    Values,
}

pub fn specialize_arguments(
    (packed, threads): (bool, Threads),
    program: &mut Program,
    stats: &mut OptimizerStats,
    mut simplify: impl FnMut(
        &mut Program,
        &mut OptimizerStats,
        (SymbolId, Exposed),
    ) -> Result<(), BadAlloc>,
) -> Result<bool, BadAlloc> {
    let (any, deferred) =
        specialize_arguments_deferring((packed, threads), program, stats, &mut simplify)?;
    for item in deferred {
        simplify(program, stats, item)?;
    }
    Ok(any)
}

pub fn specialize_arguments_deferring(
    (packed, threads): (bool, Threads),
    program: &mut Program,
    stats: &mut OptimizerStats,
    mut simplify: impl FnMut(
        &mut Program,
        &mut OptimizerStats,
        (SymbolId, Exposed),
    ) -> Result<(), BadAlloc>,
) -> Result<(bool, Vec<(SymbolId, Exposed)>), BadAlloc> {
    let mut graph = CallGraph::default();
    crate::compat::cpp_try!(build_call_graph(program, &mut graph, false, threads));
    let n = graph.functions.len() as u32;
    let mut sp = Specializer::new(program, &graph);
    crate::compat::cpp_try!(vector::assign(&mut sp.ok, n as usize, 0));
    crate::compat::cpp_try!(sp.agree.try_reserve_exact(n as usize).map_err(|_| BadAlloc));
    sp.agree.resize_with(n as usize, Vec::new);
    crate::compat::cpp_try!(sp.sites.try_reserve_exact(n as usize).map_err(|_| BadAlloc));
    sp.sites.resize_with(n as usize, Vec::new);
    for f in 0..n {
        if sp.candidate(f) {
            sp.ok[f as usize] = 1;
            let parameter_count = sp.signature_of(f).parameter_count;
            crate::compat::cpp_try!(vector::resize(
                &mut sp.agree[f as usize],
                parameter_count as usize,
                UNSEEN,
            ));
        }
    }
    let record_threads = threads.for_load(n as usize, THREAD_LOAD);
    if record_threads == Threads::ONE {
        for g in 0..n {
            crate::compat::cpp_try!(sp.record(g));
        }
    } else {
        struct RecordedSite {
            callee: u32,
            inst: InstId,
            bad: bool,
            args: Vec<Option<(bool, Value, Constant)>>,
        }
        let p: &Program = sp.program;
        let ok_ref = &sp.ok;
        let per_caller = map_each(record_threads, n as usize, |g_idx| {
            let body = p.functions[p.symbols[graph.functions[g_idx] as usize].detail as usize]
                .body
                .get()
                .expect("a call graph function has a body");
            let instructions = InstructionWindow::new(body);
            let mut recorded = Vec::new();
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while let Some(inst) = instructions.link(i) {
                    let next = inst.next;
                    if inst.op != Opcode::Call || !inst.ops[0].is(ValueKind::Symbol) {
                        i = next;
                        continue;
                    }
                    let f = graph.function_of(inst.ops[0].index);
                    if f == kNoId || ok_ref[f as usize] == 0 {
                        i = next;
                        continue;
                    }
                    let sig = p.signatures[p.functions
                        [p.symbols[graph.functions[f as usize] as usize].detail as usize]
                        .signature as usize];
                    let bad = (inst.flags & IF_SIGNATURE.0) != 0
                        || inst.extra_count != sig.parameter_count;
                    let mut args = Vec::new();
                    if !bad {
                        args.reserve(sig.parameter_count as usize);
                        for param_idx in 0..sig.parameter_count {
                            let v =
                                body.operands[inst.extra_first.wrapping_add(param_idx) as usize];
                            let r#type = p.parameters
                                [sig.first_parameter as usize + param_idx as usize]
                                .r#type;
                            let mut c = EMPTY;
                            let literal = literal_constant(body, v, &mut c) && !r#type.is_object();
                            if literal || v.is(ValueKind::Symbol) {
                                args.push(Some((literal, v, c)));
                            } else {
                                args.push(None);
                            }
                        }
                    }
                    recorded.push(RecordedSite {
                        callee: f,
                        inst: i,
                        bad,
                        args,
                    });
                    i = next;
                }
            }
            Ok::<_, BadAlloc>(recorded)
        })?;
        for (g_idx, calls) in per_caller.into_iter().enumerate() {
            let g = g_idx as u32;
            for call in calls {
                let f = call.callee;
                if sp.ok[f as usize] == 0 {
                    continue;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut sp.sites[f as usize],
                    Site {
                        caller: g,
                        inst: call.inst,
                    },
                ));
                if call.bad {
                    sp.ok[f as usize] = 0;
                    continue;
                }
                let sig = sp.program.signatures[sp.program.functions
                    [sp.program.symbols[graph.functions[f as usize] as usize].detail as usize]
                    .signature as usize];
                for (p_idx, arg) in call.args.into_iter().enumerate() {
                    let a = &mut sp.agree[f as usize][p_idx];
                    if a.varies {
                        continue;
                    }
                    let Some((literal, v, c)) = arg else {
                        a.varies = true;
                        continue;
                    };
                    if !a.seen {
                        a.seen = true;
                        a.value = v;
                        a.constant = c;
                        continue;
                    }
                    let r#type = sp.program.parameters[sig.first_parameter as usize + p_idx].r#type;
                    let same = if literal {
                        a.value.is_literal() && same_constant(r#type, &a.constant, &c)
                    } else {
                        a.value == v
                    };
                    a.varies = a.varies || !same;
                }
            }
        }
    }
    let mut changed_callers = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut changed_callers, n as usize, None));
    let mut deferred = Vec::new();
    let mut any = false;
    let mut copies = 0;
    let mut names = 0;
    let mut uses = Vec::new();
    let mut removed = Vec::new();
    // Visit a callee before its callers. Recursive components cannot be
    // specialized, so every recorded call into a candidate is still at
    // its original instruction ID. Removing an argument can make a
    // parameter of the caller unused by the time we reach it.
    for &f in &graph.bottom_up {
        let candidate = sp.ok[f as usize] != 0;
        let substituted = candidate && sp.substitute(f)? != 0;
        // Expanding i128 operations in the finishing pass already runs
        // scalar folding. A fixed high word alone needs no new pass here.
        let mut folded = false;
        if packed
            && candidate
            && !substituted
            && copies < 8
            && let Some(copy) = sp.specialize_packed(f, &mut names)?
        {
            if copy != kNoId {
                copies += 1;
            }
            folded = true;
        }
        let exposed = match substituted {
            true => Some(Exposed::Values),
            false => changed_callers[f as usize],
        };
        if !candidate {
            if let Some(exposed) = exposed {
                crate::compat::cpp_try!(vector::push(
                    &mut deferred,
                    (graph.functions[f as usize], exposed),
                ));
            }
            continue;
        }
        if let Some(exposed) = exposed {
            simplify(sp.program, stats, (graph.functions[f as usize], exposed))?;
        }
        let mut remove = false;
        let param_count = sp.agree[f as usize].len();
        if param_count != 0 {
            crate::compat::cpp_try!(count_uses(sp.body_ref(f), &mut uses));
            crate::compat::cpp_try!(vector::assign(&mut removed, param_count, 0u8));
            for p in 0..param_count {
                if uses[p] == 0 {
                    remove = true;
                    removed[p] = 1;
                }
            }
        }
        if !remove && !substituted && !folded {
            continue;
        }
        if remove {
            crate::compat::cpp_try!(sp.remove_parameters(f, &removed, &mut changed_callers));
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            stats.specialized = stats.specialized.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        stats.specialized.pre_increment();
        any = true;
    }
    Ok((any, deferred))
}

// Make a fresh, private definition with the original signature.
fn private_copy(program: &mut Program, f: SymbolId, names: &mut u32) -> Result<SymbolId, BadAlloc> {
    let mut name: ByteString;
    let mut id;
    loop {
        let mut decimal = [0u8; 10];
        let mut end = decimal.len();
        let mut value = *names;
        *names = names.wrapping_add(1);
        loop {
            end -= 1;
            decimal[end] = b'0' + (value % 10) as u8;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        let mut temporary =
            crate::compat::cpp_try!(ByteString::from_bytes(&decimal[end..]).map_err(|_| BadAlloc));
        crate::compat::cpp_try!(
            temporary
                .insert_prefix(b"__callee_copy")
                .map_err(|_| BadAlloc)
        );
        name = temporary;
        id = program.names().find_bytes(name.as_bytes());
        if !(id != 0 && program.find_symbol(id) != kNoId) {
            break;
        }
    }
    let metadata = program.symbols[f as usize].metadata;
    let detail = program.symbols[f as usize].detail;
    let name_id = crate::compat::cpp_try!(program.intern_name(name.as_bytes()));
    let copy = crate::compat::cpp_try!(program.symbol_for(name_id));
    let signature = program.functions[detail as usize].signature;
    let location = program.functions[detail as usize].location;
    let mut body_owner = NullableOwned::default();
    body_owner.reset(Some(crate::compat::cpp_try!(copy_body(
        program.functions[detail as usize]
            .body
            .get()
            .expect("a copied callee has a body"),
    ))));
    let function = Function {
        signature,
        location,
        body: body_owner,
    };
    let symbol = &mut program.symbols[copy as usize];
    symbol.kind = SymbolKind::FunctionDefinition;
    symbol.detail = program.functions.len() as u32;
    symbol.metadata = metadata;
    symbol.metadata.facts.binding = SBM_INTERNAL;
    symbol.metadata.object = 0;
    symbol.metadata.facts.flags &= !(SF_OBJECT_ROOT.0 | SF_KEEP_ALIAS.0);
    crate::compat::cpp_try!(program.functions.add(function));
    crate::compat::cpp_try!(program.order.add(copy));
    program.name_copy(f, copy)?;
    Ok(copy)
}

pub(crate) fn copy_body(source: &FunctionBody) -> Result<Owned<FunctionBody>, BadAlloc> {
    Owned::try_new_with(|| {
        let parameter_count = source.parameter_count;
        let mut temps = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut temps, &source.temps));
        let mut slots = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut slots, &source.slots));
        let mut blocks = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut blocks, &source.blocks));
        let mut layout = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut layout, &source.layout));
        let mut instructions = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut instructions, &source.instructions,));
        let mut operands = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut operands, &source.operands));
        let mut literals = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut literals, &source.literals));
        let mut locations = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(&mut locations, &source.locations));
        let mut argument_facts = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(
            &mut argument_facts,
            &source.argument_facts,
        ));
        let mut code_labels = Vec::new();
        vector::assign_copy(&mut code_labels, &source.code_labels)?;
        Ok(FunctionBody {
            construction_state: source.construction_state,
            pointer_bytes: source.pointer_bytes,
            code_labels,
            parameter_count,
            temps,
            slots,
            blocks,
            layout,
            instructions,
            operands,
            literals,
            locations,
            argument_facts,
        })
    })
}

fn writes_nothing_outside(
    program: &Program,
    body: &FunctionBody,
    graph: Option<&CallGraph>,
) -> Result<bool, BadAlloc> {
    let mut escaped = Vec::new();
    let own = |address: Value, escaped: &mut Vec<u8>| -> Result<bool, BadAlloc> {
        let at = locate(body, address);
        if !at.root.is(ValueKind::Slot) {
            return Ok(false);
        }
        if escaped.is_empty() {
            *escaped = crate::compat::cpp_try!(escaped_slots(body, true));
        }
        Ok(escaped[at.root.index as usize] == 0)
    };
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            if inst.flags & IF_VOLATILE.0 != 0
                && (inst.op == Opcode::Load || inst.op == Opcode::Store)
            {
                return Ok(false);
            }
            if inst.op == Opcode::Store || inst.op == Opcode::CopyObject {
                if !crate::compat::cpp_try!(own(inst.ops[1], &mut escaped)) {
                    return Ok(false);
                }
            } else if inst.op == Opcode::ZeroInit {
                if !crate::compat::cpp_try!(own(inst.ops[0], &mut escaped)) {
                    return Ok(false);
                }
            } else if inst.op == Opcode::Call {
                let defined = graph.is_some()
                    && inst.ops[0].is(ValueKind::Symbol)
                    && graph.unwrap().function_of(inst.ops[0].index) != kNoId;
                if !defined && call_may_write_memory(program, inst) {
                    return Ok(false);
                }
            } else if may_write_memory(program, inst) {
                return Ok(false);
            }
            i = inst.next;
        }
    }
    Ok(true)
}
fn bounded_writes(program: &Program, body: &FunctionBody) -> Result<FunctionWrites, BadAlloc> {
    let mut out = FunctionWrites::default();
    let mut escaped = Vec::new();
    let mut record = |address: Value, bytes: u64| -> Result<bool, BadAlloc> {
        if bytes == 0 {
            return Ok(true);
        }
        let at = locate(body, address);
        if !at.known {
            return Ok(false);
        }
        if at.root.is(ValueKind::Slot) {
            if escaped.is_empty() {
                escaped = escaped_slots(body, true)?;
            }
            return Ok(escaped[at.root.index as usize] == 0);
        }
        if !at.root.is(ValueKind::Temp)
            || at.root.index >= body.parameter_count
            || at.offset < 0
            || !body.temps[at.root.index as usize].r#type.is_pointer()
            || bytes > (i64::MAX - at.offset) as u64
            || (out.parameter != kNoId && out.parameter != at.root.index)
        {
            return Ok(false);
        }
        out.parameter = at.root.index;
        out.bytes = out.bytes.max((at.offset as u64).wrapping_add(bytes));
        Ok(true)
    };
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.flags & IF_VOLATILE.0 != 0 || inst.op == Opcode::FrameAddress {
                return Ok(FunctionWrites::default());
            }
            if inst.op == Opcode::Store
                || inst.op == Opcode::CopyObject
                || inst.op == Opcode::ZeroInit
            {
                let address = inst.ops[if inst.op == Opcode::ZeroInit { 0 } else { 1 }];
                let bytes = if inst.op == Opcode::Store {
                    storage_bytes(inst.r#type)
                } else {
                    inst.immediate as u64
                };
                if !record(address, bytes)? {
                    return Ok(FunctionWrites::default());
                }
            } else if inst.op == Opcode::Call && call_may_write_memory(program, inst) {
                let callee = bounded_call_writes(program, inst);
                if callee.is_none()
                    || !record(
                        body.operands
                            [inst.extra_first.wrapping_add(callee.unwrap().parameter) as usize],
                        callee.unwrap().bytes,
                    )?
                {
                    return Ok(FunctionWrites::default());
                }
            } else if may_write_memory(program, inst) {
                return Ok(FunctionWrites::default());
            }
            i = body.instructions[i as usize].next;
        }
    }
    Ok(out)
}

fn uses_without_keeping(program: &Program, inst: &Instruction, at: u32, extended: bool) -> bool {
    match inst.op {
        Opcode::Load
        | Opcode::AtomicLoad
        | Opcode::AtomicAddFetch
        | Opcode::AtomicExchange
        | Opcode::ZeroInit
        | Opcode::Index => at == 0,
        Opcode::Store | Opcode::AtomicStore => at == 1,
        Opcode::AtomicCompareExchange => at == 0 || at == 1,
        Opcode::CopyObject | Opcode::Compare | Opcode::Phi => true,
        Opcode::Copy => inst.r#type.is_pointer(),
        Opcode::Select => at != 0,
        Opcode::Branch => at == 0,
        Opcode::Call => {
            at >= 3
                && (unkept_argument(program, inst, at - 3)
                    || (extended && at == 3 && alias_arg0_builtin(program, inst).is_some()))
        }
        _ => false,
    }
}

fn pointer_parameter_mask(body: &FunctionBody) -> u64 {
    let count = body.parameter_count.min(64);
    let mut mask = 0u64;
    for p in 0..count {
        if body.temps[p as usize].r#type.is_pointer() {
            mask |= 1u64 << p;
        }
    }
    mask
}

fn unkept_parameters(
    program: &Program,
    body: &FunctionBody,
    extended: bool,
) -> Result<u64, BadAlloc> {
    let count = body.parameter_count.min(64);
    let mut from = Vec::new();
    vector::assign(&mut from, body.temps.len(), 0u64)?;
    let mut unkept = 0u64;
    for p in 0..count {
        if body.temps[p as usize].r#type.is_pointer() {
            from[p as usize] = 1u64 << p;
            unkept |= from[p as usize];
        }
    }
    if unkept == 0 {
        return Ok(0);
    }
    #[inline(always)]
    fn bits_of<'t>(temp_sp: IndexSpace<'t>, v: Value, from: DenseSlice<'t, '_, u64>) -> u64 {
        if v.is(ValueKind::Temp)
            && let Some(t) = temp_sp.get(v.index)
        {
            return from[t];
        }
        0
    }
    crate::compat::cpp_try!(IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blk_sp, inst_sp, temp_sp| -> Result<(), BadAlloc> {
            let blocks = blk_sp.slice(&body.blocks);
            let instructions = inst_sp.slice(&body.instructions);
            let mut from_d = temp_sp.slice_mut(&mut from);
            let layout = blk_sp.validate_slice(&body.layout);
            let mut grew = true;
            while grew {
                grew = false;
                for &b in layout {
                    let mut i = blocks[b].first;
                    while let Some(id) = inst_sp.next_link(i) {
                        let inst = &instructions[id];
                        let Some(res) = temp_sp.next_link(inst.result) else {
                            i = inst.next;
                            continue;
                        };
                        let mut bits = 0;
                        if inst.op == Opcode::Index
                            || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
                        {
                            bits = bits_of(temp_sp, inst.ops[0], from_d.as_ref());
                        } else if extended && alias_arg0_builtin(program, inst).is_some() {
                            bits = bits_of(
                                temp_sp,
                                body.operands[inst.extra_first as usize],
                                from_d.as_ref(),
                            );
                        } else if inst.op == Opcode::Select {
                            bits = bits_of(temp_sp, inst.ops[1], from_d.as_ref())
                                | bits_of(temp_sp, inst.ops[2], from_d.as_ref());
                        } else if inst.op == Opcode::Phi {
                            let from_s = from_d.as_ref();
                            for_each_operand_const(body, inst, |v| {
                                bits |= bits_of(temp_sp, *v, from_s);
                                Ok::<(), BadAlloc>(())
                            })?;
                        }
                        if from_d[res] | bits != from_d[res] {
                            from_d[res] |= bits;
                            grew = true;
                        }
                        i = inst.next;
                    }
                }
            }
            let from_s = from_d.into_shared();
            for &b in layout {
                let mut i = blocks[b].first;
                while unkept != 0 {
                    let Some(id) = inst_sp.next_link(i) else {
                        break;
                    };
                    let inst = &instructions[id];
                    let mut position = 0u32;
                    for_each_operand_const(body, inst, |v| {
                        let at = position;
                        position = position.wrapping_add(1);
                        let bits = bits_of(temp_sp, *v, from_s);
                        if bits != 0 && !uses_without_keeping(program, inst, at, extended) {
                            unkept &= !bits;
                        }
                        Ok::<(), BadAlloc>(())
                    })?;
                    i = inst.next;
                }
            }
            Ok(())
        },
    ));
    Ok(unkept)
}

pub fn infer_optimized_readonly(program: &mut Program, id: SymbolId) -> Result<bool, BadAlloc> {
    let symbol = &program.symbols[id as usize];
    if symbol.kind != SymbolKind::FunctionDefinition
        || symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0
        || program.functions[symbol.detail as usize].body.is_null()
    {
        return Ok(false);
    }
    if program
        .read_only_functions
        .get(id as usize)
        .is_some_and(|&known| known != 0)
    {
        return Ok(true);
    }
    let readonly = writes_nothing_outside(
        program,
        program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("the guard established a body"),
        None,
    )?;
    if readonly {
        program
            .read_only_functions
            .set_overlaid(id as usize, 1, 0)?;
    }
    Ok(readonly)
}

pub fn infer_function_memory(program: &mut Program) -> Result<bool, BadAlloc> {
    infer_function_memory_with(program, false, Threads::ONE)
}

/// Partition `graph.bottom_up` into order-preserving DAG levels:
/// - for every forward edge `f -> g` (`place[g] < place[f]`), `level[f] > level[g]`
///   so `f` observes `g`'s updated facts;
/// - for every back-edge `f -> g` (`place[g] > place[f]`), `level[g] > level[f]`
///   so `f` observes `g`'s initial facts before `g` runs.
///
/// Every level bucket is free of internal dependencies and running level by level
/// produces bit-for-bit identical results to serial `bottom_up`.
fn partition_bottom_up_levels(graph: &CallGraph, threads: Threads) -> Vec<Vec<u32>> {
    let n = graph.functions.len();
    if threads == Threads::ONE || n == 0 {
        return Vec::new();
    }
    let mut place = vec![0u32; n];
    for (p, &f) in graph.bottom_up.iter().enumerate() {
        place[f as usize] = p as u32;
    }
    let mut level = vec![0u32; n];
    let mut max_level = 0u32;
    for (p, &f) in graph.bottom_up.iter().enumerate() {
        let mut lv = level[f as usize];
        for k in graph.callee_first[f as usize]..graph.callee_first[f.wrapping_add(1) as usize] {
            let g = graph.callees[k as usize];
            if place[g as usize] < p as u32 {
                lv = lv.max(level[g as usize] + 1);
            }
        }
        level[f as usize] = lv;
        max_level = max_level.max(lv);
        for k in graph.callee_first[f as usize]..graph.callee_first[f.wrapping_add(1) as usize] {
            let g = graph.callees[k as usize];
            if place[g as usize] > p as u32 {
                level[g as usize] = level[g as usize].max(lv + 1);
            }
        }
    }
    let mut buckets = vec![Vec::new(); max_level as usize + 1];
    for &f in &graph.bottom_up {
        buckets[level[f as usize] as usize].push(f);
    }
    buckets
}

fn enqueue_unkept_callers(
    program: &Program,
    graph: &CallGraph,
    caller_first: &[u32],
    callers: &[u32],
    f: u32,
    queued: &mut [u8],
    work: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    for k in caller_first[f as usize]..caller_first[f.wrapping_add(1) as usize] {
        let caller = callers[k as usize];
        let cs = graph.functions[caller as usize];
        if queued[caller as usize] == 0
            && program.unkept_parameters[cs as usize] != 0
            && program.symbols[cs as usize].metadata.facts.flags & SF_REPLACEABLE.0 == 0
        {
            queued[caller as usize] = 1;
            vector::push(work, caller)?;
        }
    }
    Ok(())
}

fn infer_extended_unkept_parameters(
    program: &mut Program,
    graph: &CallGraph,
    caller_first: &[u32],
    callers: &[u32],
    levels: &[Vec<u32>],
    work: &mut Vec<u32>,
    threads: Threads,
) -> Result<bool, BadAlloc> {
    let n = graph.functions.len() as u32;
    let mut any = false;
    for s in 0..program.symbols.len() as u32 {
        let mask = builtin_unkept_mask(program, s);
        if mask != 0 {
            program.unkept_parameters[s as usize] = mask;
            any = true;
        }
    }
    for f in 0..n {
        let s = graph.functions[f as usize];
        let symbol = &program.symbols[s as usize];
        if symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0 {
            continue;
        }
        let body = program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("a call graph function has a body");
        program.unkept_parameters[s as usize] = pointer_parameter_mask(body);
    }
    let mut queued = Vec::new();
    vector::assign(&mut queued, n as usize, 0u8)?;
    let mut visits = Vec::new();
    vector::assign(&mut visits, n as usize, 0u8)?;
    work.clear();
    if !levels.is_empty() {
        let mut changed = vec![false; n as usize];
        for bucket in levels {
            let bucket_threads = threads.for_load(bucket.len(), LEVEL_LOAD);
            let results = map_each(bucket_threads, bucket.len(), |idx| {
                let f = bucket[idx];
                let s = graph.functions[f as usize];
                let symbol = &program.symbols[s as usize];
                if symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0 {
                    return Ok::<_, BadAlloc>(None);
                }
                let old = program.unkept_parameters[s as usize];
                if old == 0 {
                    return Ok(None);
                }
                let body = program.functions[symbol.detail as usize]
                    .body
                    .get()
                    .expect("a call graph function has a body");
                let updated = unkept_parameters(program, body, true)? & old;
                Ok((updated != old).then_some(updated))
            })?;
            for (&f, updated) in bucket.iter().zip(results) {
                if let Some(updated) = updated {
                    let s = graph.functions[f as usize];
                    program.unkept_parameters[s as usize] = updated;
                    changed[f as usize] = true;
                }
            }
        }
        // Queue callers in exact `bottom_up` order so the fixed-point loop
        // visits the same sequence as a single thread.
        for &f in &graph.bottom_up {
            if changed[f as usize] {
                enqueue_unkept_callers(
                    program,
                    graph,
                    caller_first,
                    callers,
                    f,
                    &mut queued,
                    work,
                )?;
            }
        }
    } else {
        for &f in &graph.bottom_up {
            let s = graph.functions[f as usize];
            let symbol = &program.symbols[s as usize];
            if symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0 {
                continue;
            }
            let old = program.unkept_parameters[s as usize];
            if old == 0 {
                continue;
            }
            let body = program.functions[symbol.detail as usize]
                .body
                .get()
                .expect("a call graph function has a body");
            let updated = unkept_parameters(program, body, true)? & old;
            if updated != old {
                program.unkept_parameters[s as usize] = updated;
                enqueue_unkept_callers(
                    program,
                    graph,
                    caller_first,
                    callers,
                    f,
                    &mut queued,
                    work,
                )?;
            }
        }
    }
    while let Some(f) = work.pop() {
        queued[f as usize] = 0;
        let s = graph.functions[f as usize];
        let old = program.unkept_parameters[s as usize];
        if old == 0 {
            continue;
        }
        let symbol = &program.symbols[s as usize];
        let body = program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("a call graph function has a body");
        let mut updated = unkept_parameters(program, body, true)? & old;
        if updated != old {
            visits[f as usize] = visits[f as usize].saturating_add(1);
            if visits[f as usize] >= 6 {
                updated = 0;
            }
            program.unkept_parameters[s as usize] = updated;
            enqueue_unkept_callers(program, graph, caller_first, callers, f, &mut queued, work)?;
        }
    }
    Ok(any)
}

fn infer_bounded_writes_and_unkept(
    program: &mut Program,
    graph: &CallGraph,
    writes: &[u8],
    levels: &[Vec<u32>],
    extended: bool,
    threads: Threads,
) -> Result<bool, BadAlloc> {
    let mut any = false;
    if !levels.is_empty() {
        for bucket in levels {
            let bucket_threads = threads.for_load(bucket.len(), LEVEL_LOAD);
            let results = map_each(bucket_threads, bucket.len(), |idx| {
                let f = bucket[idx];
                let s = graph.functions[f as usize];
                let symbol = &program.symbols[s as usize];
                if symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0 {
                    return Ok::<_, BadAlloc>((None, None));
                }
                let body = program.functions[symbol.detail as usize]
                    .body
                    .get()
                    .expect("a call graph function has a body");
                let unkept = if !extended {
                    unkept_parameters(program, body, false)?
                } else {
                    program.unkept_parameters[s as usize]
                };
                let fw = if writes[f as usize] == 0 || graph.recursive[f as usize] != 0 {
                    None
                } else {
                    let mut fw = bounded_writes(program, body)?;
                    if fw.parameter == 0
                        && symbol.metadata.facts.binding == SBM_INTERNAL
                        && fw.bytes == exclusive_result_bytes(program, s)
                        && unkept & 1 != 0
                    {
                        fw.initializes_result =
                            super::copy_coalescing_cpp::initializes_result(body, fw.bytes);
                    }
                    Some(fw)
                };
                Ok((Some(unkept), fw))
            })?;
            for (&f, (unkept, fw)) in bucket.iter().zip(results) {
                let s = graph.functions[f as usize];
                if let Some(unkept) = unkept {
                    if !extended {
                        program.unkept_parameters[s as usize] = unkept;
                    }
                    any = any || unkept != 0;
                }
                if let Some(fw) = fw {
                    any = any || fw.bytes != 0;
                    program.function_writes[s as usize] = fw;
                }
            }
        }
    } else {
        for &f in &graph.bottom_up {
            let s = graph.functions[f as usize];
            let symbol = &program.symbols[s as usize];
            if symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0 {
                continue;
            }
            // The body borrows the program's function table, beside the fact
            // vectors stored below.
            let body = program.functions[symbol.detail as usize]
                .body
                .get()
                .expect("a call graph function has a body");
            if !extended {
                program.unkept_parameters[s as usize] = unkept_parameters(program, body, false)?;
            }
            any = any || program.unkept_parameters[s as usize] != 0;
            if writes[f as usize] == 0 || graph.recursive[f as usize] != 0 {
                continue;
            }
            let mut fw = bounded_writes(program, body)?;
            if fw.parameter == 0
                && symbol.metadata.facts.binding == SBM_INTERNAL
                && fw.bytes == exclusive_result_bytes(program, s)
                && program.unkept_parameters[s as usize] & 1 != 0
            {
                fw.initializes_result =
                    super::copy_coalescing_cpp::initializes_result(body, fw.bytes);
            }
            program.function_writes[s as usize] = fw;
            any = any || program.function_writes[s as usize].bytes != 0;
        }
    }
    Ok(any)
}

pub fn infer_function_memory_with(
    program: &mut Program,
    extended: bool,
    threads: Threads,
) -> Result<bool, BadAlloc> {
    let mut graph = CallGraph::default();
    crate::compat::cpp_try!(build_call_graph(program, &mut graph, false, threads));
    let n = graph.functions.len() as u32;
    let threads = threads.for_load(n as usize, THREAD_LOAD);
    let mut writes = map_each(threads, n as usize, |f| {
        let symbol = &program.symbols[graph.functions[f] as usize];
        let body = program.functions[symbol.detail as usize].body.get();
        let body = body.expect("a call graph function has a body");
        let writes = symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0
            || !writes_nothing_outside(program, body, Some(&graph))?;
        Ok::<_, BadAlloc>(u8::from(writes))
    })?;
    let mut work: Vec<u32> = (0..n).filter(|&f| writes[f as usize] != 0).collect();
    let mut caller_first = Vec::new();
    crate::compat::cpp_try!(vector::assign(
        &mut caller_first,
        n.wrapping_add(1) as usize,
        0u32,
    ));
    let mut callers = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut callers, graph.callees.len(), 0u32));
    for &callee in &graph.callees {
        caller_first[callee.wrapping_add(1) as usize] =
            caller_first[callee.wrapping_add(1) as usize].wrapping_add(1);
    }
    for f in 0..n {
        caller_first[f.wrapping_add(1) as usize] =
            caller_first[f.wrapping_add(1) as usize].wrapping_add(caller_first[f as usize]);
    }
    let mut at = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(
        &mut at,
        &caller_first[..caller_first.len() - 1],
    ));
    for g in 0..n {
        for k in graph.callee_first[g as usize]..graph.callee_first[g.wrapping_add(1) as usize] {
            let index = &mut at[graph.callees[k as usize] as usize];
            callers[*index as usize] = g;
            *index = index.wrapping_add(1);
        }
    }
    while !work.is_empty() {
        let f = *work.last().unwrap();
        work.pop();
        for k in caller_first[f as usize]..caller_first[f.wrapping_add(1) as usize] {
            if writes[callers[k as usize] as usize] == 0 {
                writes[callers[k as usize] as usize] = 1;
                crate::compat::cpp_try!(vector::push(&mut work, callers[k as usize]));
            }
        }
    }
    let mut any = false;
    crate::compat::cpp_try!(vector::assign(
        program.read_only_functions.as_mut_vec(),
        program.symbols.len(),
        0u8,
    ));
    for f in 0..n {
        if writes[f as usize] == 0 {
            program.read_only_functions[graph.functions[f as usize] as usize] = 1;
            any = true;
        }
    }
    vector::assign(
        program.function_writes.as_mut_vec(),
        program.symbols.len(),
        FunctionWrites::default(),
    )?;
    vector::assign(
        program.unkept_parameters.as_mut_vec(),
        program.symbols.len(),
        0,
    )?;
    let levels = partition_bottom_up_levels(&graph, threads);
    if extended {
        any |= infer_extended_unkept_parameters(
            program,
            &graph,
            &caller_first,
            &callers,
            &levels,
            &mut work,
            threads,
        )?;
    }
    any |= infer_bounded_writes_and_unkept(program, &graph, &writes, &levels, extended, threads)?;
    Ok(any)
}

/// Marks the functions that cannot return without a call of a cold one.
pub fn propagate_cold_functions(program: &mut Program, threads: Threads) -> Result<bool, BadAlloc> {
    let mut graph = CallGraph::default();
    build_call_graph(program, &mut graph, false, threads)?;
    let count = graph.functions.len();
    let mut rare = map_each(threads.for_load(count, THREAD_LOAD), count, |f| {
        turns_cold(program, graph.functions[f])
    })?;
    // One more cold callee can only make a caller cold too.
    let mut changed = false;
    for &f in &graph.bottom_up {
        let callees = graph.callee_first[f as usize]..graph.callee_first[f as usize + 1];
        let callees = &graph.callees[callees.start as usize..callees.end as usize];
        let s = graph.functions[f as usize];
        if !rare[f as usize] && callees.iter().any(|&g| g != f && rare[g as usize]) {
            rare[f as usize] = turns_cold(program, s)?;
        }
        if rare[f as usize] {
            program.symbols[s as usize].metadata.facts.flags |= SF_COLD.0;
            changed = true;
        }
    }
    Ok(changed)
}

/// Whether a function that is not cold yet runs into a cold call on each of
/// its ways.
fn turns_cold(program: &Program, s: SymbolId) -> Result<bool, BadAlloc> {
    let symbol = &program.symbols[s as usize];
    let facts = symbol.metadata.facts;
    if facts.flags & (SF_COLD.0 | SF_FORCE_INLINE.0 | SF_REPLACEABLE.0) != 0
        || facts.role == SR_ENTRY
        || facts.role == SR_INIT
        || facts.role == SR_FINI
    {
        return Ok(false);
    }
    let Some(body) = program.functions[symbol.detail as usize].body.get() else {
        return Ok(false);
    };
    let sig = &program.signatures[program.functions[symbol.detail as usize].signature as usize];
    if sig.boundary.returns == CRM_NORETURN
        || body.layout.is_empty()
        || !body.code_labels.is_empty()
    {
        return Ok(false);
    }
    let mut has_eh_region = false;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if matches!(
                inst.op,
                Opcode::EhTry
                    | Opcode::EhCleanup
                    | Opcode::EhCatch
                    | Opcode::EhFilter
                    | Opcode::EhCatchAll
            ) {
                has_eh_region = true;
                break;
            }
            i = inst.next;
        }
        if has_eh_region {
            break;
        }
    }
    if has_eh_region {
        return Ok(false);
    }
    let mut visited = Vec::new();
    let mut queue = Vec::new();
    vector::assign(&mut visited, body.blocks.len(), 0u8)?;
    let entry = body.layout[0];
    visited[entry as usize] = 1;
    vector::push(&mut queue, entry)?;
    let mut head = 0usize;
    let mut saw_cold = false;
    let mut reached_normal = false;
    while head < queue.len() && !reached_normal {
        let b = queue[head];
        head += 1;
        let mut i = body.blocks[b as usize].first;
        let mut stopped = false;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            match inst.op {
                Opcode::Call => {
                    if inst.flags & IF_SIGNATURE.0 == 0 && inst.ops[0].is(ValueKind::Symbol) {
                        let callee = &program.symbols[inst.ops[0].index as usize];
                        // A throw leaves for a handler, and the handler
                        // may be the caller's: the function then runs as
                        // often as that caller does.  Only an end that
                        // nothing resumes from says the function is rare.
                        if callee.metadata.facts.role == SR_EH_THROW
                            || callee.metadata.facts.role == SR_EH_RETHROW
                        {
                            reached_normal = true;
                            break;
                        }
                        let is_cold = callee.metadata.facts.flags & SF_COLD.0 != 0
                            || callee.metadata.facts.role == SR_TERMINATE
                            || program
                                .call_signature(inst)
                                .is_some_and(|sig| sig.boundary.returns == CRM_NORETURN);
                        if is_cold {
                            saw_cold = true;
                            stopped = true;
                            break;
                        }
                    }
                }
                Opcode::Unreachable => {
                    saw_cold = true;
                    stopped = true;
                    break;
                }
                Opcode::Return
                | Opcode::IndirectJump
                | Opcode::Asm
                | Opcode::Throw
                | Opcode::Resume => {
                    reached_normal = true;
                    break;
                }
                _ => {}
            }
            i = inst.next;
        }
        if !stopped && !reached_normal && body.blocks[b as usize].last != kNoId {
            let term = &body.instructions[body.blocks[b as usize].last as usize];
            for_each_successor_const(body, term, |target| {
                if (target as usize) < visited.len() && visited[target as usize] == 0 {
                    visited[target as usize] = 1;
                    vector::push(&mut queue, target)?;
                }
                Ok::<(), BadAlloc>(())
            })?;
        }
    }
    Ok(saw_cold && !reached_normal)
}
const kCalleeCopyCap: u64 = 400;
const kCalleeCopies: usize = 32;
const kCalleeCopyRounds: u32 = 2;
#[repr(C)]
#[derive(Clone, Copy)]
struct CalleeCopy {
    function: SymbolId,
    parameter: u32,
    argument: SymbolId,
    copy: SymbolId,
}
struct CalleeCopier<'a> {
    program: &'a mut Program,
    called: Vec<u64>,
    copies: Vec<CalleeCopy>,
    names: u32,
}
impl Drop for CalleeCopier<'_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.copies));
        drop(mem::take(&mut self.called));
    }
}
struct RestoreCopierBody<'c, 'a> {
    copier: &'c mut CalleeCopier<'a>,
    detail: usize,
    owner: NullableOwned<FunctionBody>,
}
impl Drop for RestoreCopierBody<'_, '_> {
    fn drop(&mut self) {
        if !self.owner.is_null() {
            self.copier.program.functions[self.detail].body = mem::take(&mut self.owner);
        }
    }
}
impl<'a> CalleeCopier<'a> {
    fn new(program: &'a mut Program) -> Self {
        Self {
            program,
            called: Vec::new(),
            copies: Vec::new(),
            names: 0,
        }
    }
    // body_of as a reference: None where body_of is null.
    fn body_ref(&self, s: SymbolId) -> Option<&FunctionBody> {
        let symbol = &self.program.symbols[s as usize];
        if symbol.kind == SymbolKind::FunctionDefinition {
            self.program.functions[symbol.detail as usize].body.get()
        } else {
            None
        }
    }
    fn measure(&mut self, s: SymbolId) -> Result<(), BadAlloc> {
        if s as usize >= self.called.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.called,
                self.program.symbols.len(),
                0,
            ));
        }
        let program: &Program = self.program;
        let symbol = &program.symbols[s as usize];
        let Some(body) = self.body_ref(s) else {
            return Ok(());
        };
        let sig = &program.signatures[program.functions[symbol.detail as usize].signature as usize];
        if !body.code_labels.is_empty()
            || symbol.metadata.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) != 0
            || sig.boundary.arity != CAM_FIXED
            || instruction_count(body) > kCalleeCopyCap
        {
            return Ok(());
        }
        let mut mask = 0u64;
        let instructions = InstructionWindow::new(body);
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while let Some(inst) = instructions.link(i) {
                if inst.op == Opcode::Call
                    && inst.ops[0].is(ValueKind::Temp)
                    && inst.ops[0].index < body.parameter_count
                    && inst.ops[0].index < 64
                {
                    mask |= 1u64 << inst.ops[0].index;
                }
                i = inst.next;
            }
        }
        self.called[s as usize] = mask;
        Ok(())
    }
    fn copy_for(
        &mut self,
        f: SymbolId,
        parameter: u32,
        argument: SymbolId,
    ) -> Result<SymbolId, StringError> {
        for c in &self.copies {
            if c.function == f && c.parameter == parameter && c.argument == argument {
                return Ok(c.copy);
            }
        }
        if self.copies.len() >= kCalleeCopies {
            return Ok(kNoId);
        }
        let program = &mut *self.program;
        let copy = private_copy(program, f, &mut self.names)?;
        let symbol = &program.symbols[copy as usize];
        let body = program.functions[symbol.detail as usize]
            .body
            .get_mut()
            .expect("the copy has a body");
        let value = Value::symbol(argument);
        for at in 0..body.layout.len() {
            let b = body.layout[at];
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                let called = for_each_operand_mut(&mut body.operands, inst, |v| {
                    if v.is(ValueKind::Temp) && v.index == parameter {
                        *v = value;
                    }
                    Ok::<(), BadAlloc>(())
                });
                crate::compat::cpp_try!(called);
                i = body.instructions[i as usize].next;
            }
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.copies,
            CalleeCopy {
                function: f,
                parameter,
                argument,
                copy,
            },
        ));
        crate::compat::cpp_try!(self.measure(copy));
        Ok(copy)
    }
    fn scan(&mut self, g: SymbolId, make: bool) -> Result<bool, StringError> {
        let mut made = false;
        let g_detail = self.program.symbols[g as usize].detail as usize;
        let owner = mem::take(&mut self.program.functions[g_detail].body);
        let mut guard = RestoreCopierBody {
            copier: self,
            detail: g_detail,
            owner,
        };
        let layout_len = guard
            .owner
            .get()
            .expect("a scanned function has a body")
            .layout
            .len();
        for at in 0..layout_len {
            let mut i = {
                let body = guard.owner.get().expect("a scanned function has a body");
                let b = body.layout[at];
                body.blocks[b as usize].first
            };
            while i != kNoId {
                let Some((next, f, extra_first, extra_count)) = ({
                    let body = guard.owner.get().expect("a scanned function has a body");
                    let instructions = InstructionWindow::new(body);
                    let called = &guard.copier.called;
                    let mut found = None;
                    while let Some(inst) = instructions.link(i) {
                        let next = inst.next;
                        if inst.op != Opcode::Call
                            || !inst.ops[0].is(ValueKind::Symbol)
                            || inst.flags & IF_SIGNATURE.0 != 0
                        {
                            i = next;
                            continue;
                        }
                        let f = inst.ops[0].index;
                        if f as usize >= called.len() || called[f as usize] == 0 {
                            i = next;
                            continue;
                        }
                        found = Some((next, f, inst.extra_first, inst.extra_count));
                        break;
                    }
                    found
                }) else {
                    break;
                };
                let mut k = 0u32;
                while k < extra_count && k < 64 {
                    let v = {
                        let body = guard.owner.get().expect("a scanned function has a body");
                        let mut v = body.operands[extra_first.wrapping_add(k) as usize];
                        if v.is(ValueKind::Temp)
                            && v.index >= body.parameter_count
                            && body.temps[v.index as usize].def != kNoId
                            && body.instructions[body.temps[v.index as usize].def as usize].op
                                == Opcode::Addr
                        {
                            v = body.instructions[body.temps[v.index as usize].def as usize].ops[0];
                        }
                        v
                    };
                    if guard.copier.called[f as usize] & (1u64 << k) == 0
                        || !v.is(ValueKind::Symbol)
                        || (v.index != g && guard.copier.body_ref(v.index).is_none())
                    {
                        k = k.wrapping_add(1);
                        continue;
                    }
                    // A direct call could reference discardable text in
                    // another section.
                    let section = guard.copier.program.symbols[v.index as usize]
                        .metadata
                        .section;
                    if section != 0
                        && section != guard.copier.program.symbols[f as usize].metadata.section
                    {
                        k = k.wrapping_add(1);
                        continue;
                    }
                    let mut copy = kNoId;
                    for c in &guard.copier.copies {
                        if c.function == f && c.parameter == k && c.argument == v.index {
                            copy = c.copy;
                        }
                    }
                    if copy == kNoId && make {
                        // Restore g's body while copy_for runs (handles f == g self-recursion).
                        guard.copier.program.functions[guard.detail].body =
                            mem::take(&mut guard.owner);
                        let copy_res = guard.copier.copy_for(f, k, v.index);
                        guard.owner =
                            mem::take(&mut guard.copier.program.functions[guard.detail].body);
                        copy = crate::compat::cpp_try!(copy_res);
                        made = made || copy != kNoId;
                    }
                    if copy != kNoId {
                        guard
                            .owner
                            .get_mut()
                            .expect("a scanned function has a body")
                            .instructions[i as usize]
                            .ops[0] = Value::symbol(copy);
                        break;
                    }
                    k = k.wrapping_add(1);
                }
                i = next;
            }
        }
        Ok(made)
    }
}
fn measure_callee_mask(program: &Program, s: SymbolId) -> u64 {
    let symbol = &program.symbols[s as usize];
    if symbol.kind != SymbolKind::FunctionDefinition {
        return 0;
    }
    let Some(body) = program.functions[symbol.detail as usize].body.get() else {
        return 0;
    };
    let sig = &program.signatures[program.functions[symbol.detail as usize].signature as usize];
    if !body.code_labels.is_empty()
        || symbol.metadata.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) != 0
        || sig.boundary.arity != CAM_FIXED
        || instruction_count(body) > kCalleeCopyCap
    {
        return 0;
    }
    let mut mask = 0u64;
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            if inst.op == Opcode::Call
                && inst.ops[0].is(ValueKind::Temp)
                && inst.ops[0].index < body.parameter_count
                && inst.ops[0].index < 64
            {
                mask |= 1u64 << inst.ops[0].index;
            }
            i = inst.next;
        }
    }
    mask
}

fn caller_calls_marked(program: &Program, called: &[u64], s: SymbolId) -> bool {
    let symbol = &program.symbols[s as usize];
    if symbol.kind != SymbolKind::FunctionDefinition {
        return false;
    }
    let Some(body) = program.functions[symbol.detail as usize].body.get() else {
        return false;
    };
    let instructions = InstructionWindow::new(body);
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = instructions.link(i) {
            if inst.op == Opcode::Call
                && inst.ops[0].is(ValueKind::Symbol)
                && inst.flags & IF_SIGNATURE.0 == 0
            {
                let f = inst.ops[0].index as usize;
                if f < called.len() && called[f] != 0 {
                    return true;
                }
            }
            i = inst.next;
        }
    }
    false
}

pub fn copy_for_callees(
    program: &mut Program,
    stats: &mut OptimizerStats,
    threads: Threads,
) -> Result<bool, StringError> {
    let mut copier = CalleeCopier::new(program);
    let sym_count = copier.program.symbols.len();
    let par = threads.for_load(sym_count, THREAD_LOAD);
    if par == Threads::ONE {
        crate::compat::cpp_try!(vector::assign(&mut copier.called, sym_count, 0u64));
        for s in 0..sym_count as u32 {
            if copier.program.symbols[s as usize].kind == SymbolKind::FunctionDefinition {
                crate::compat::cpp_try!(copier.measure(s));
            }
        }
    } else {
        let p: &Program = copier.program;
        copier.called = map_each(par, sym_count, |s| {
            Ok::<_, BadAlloc>(measure_callee_mask(p, s as u32))
        })?;
    }
    if !copier.called.iter().any(|&m| m != 0) {
        return Ok(false);
    }
    let mut any = false;
    for _round in 0..kCalleeCopyRounds {
        let mut made = false;
        let count = copier.program.symbols.len();
        let par_scan = threads.for_load(count, THREAD_LOAD);
        if par_scan == Threads::ONE {
            for s in 0..count as u32 {
                if copier.body_ref(s).is_some() {
                    let called = copier.scan(s, true);
                    made = crate::compat::cpp_try!(called) || made;
                }
            }
        } else {
            let p: &Program = copier.program;
            let called_ref: &[u64] = &copier.called;
            let hits = map_each(par_scan, count, |s| {
                Ok::<_, BadAlloc>(caller_calls_marked(p, called_ref, s as u32))
            })?;
            for (s, hit) in hits.into_iter().enumerate() {
                if hit {
                    let called = copier.scan(s as u32, true);
                    made = crate::compat::cpp_try!(called) || made;
                }
            }
        }
        if !made {
            break;
        }
        any = true;
    }
    let mut index = 0usize;
    while index < copier.copies.len() {
        let copy = copier.copies[index].copy;
        let called = copier.scan(copy, false);
        crate::compat::cpp_try!(called);
        index += 1;
    }
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.specialized = stats
            .specialized
            .wrapping_add(copier.copies.len() as u32 as u64);
    }
    #[cfg(feature = "telemetry-off")]
    stats
        .specialized
        .add_value(copier.copies.len() as u32 as u64);
    Ok(any)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ForwardArgument {
    value: Value,
    literal: Literal,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ForwardState {
    #[default]
    Unseen,
    Visiting,
    Resolved,
    Rejected,
}
#[repr(C)]
struct ForwardCall {
    call: InstId,
    target: SymbolId,
    state: ForwardState,
    arguments: Vec<ForwardArgument>,
}
impl Default for ForwardCall {
    fn default() -> Self {
        Self {
            call: kNoId,
            target: kNoId,
            state: ForwardState::Unseen,
            arguments: Vec::new(),
        }
    }
}
struct CallForwarding<'a> {
    program: &'a mut Program,
    forwards: Vec<ForwardCall>,
    actual: Vec<Value>,
}
impl Drop for CallForwarding<'_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.actual));
        drop(mem::take(&mut self.forwards));
    }
}
struct RestoreForwardBody<'f, 'a> {
    forwarding: &'f mut CallForwarding<'a>,
    detail: usize,
    owner: NullableOwned<FunctionBody>,
}
impl Drop for RestoreForwardBody<'_, '_> {
    fn drop(&mut self) {
        self.forwarding.program.functions[self.detail].body = mem::take(&mut self.owner);
    }
}
impl<'a> CallForwarding<'a> {
    fn new(program: &'a mut Program) -> Result<Self, BadAlloc> {
        let mut forwards = Vec::new();
        let count = program.symbols.len();
        vector::resize_default(&mut forwards, count)?;
        Ok(Self {
            program,
            forwards,
            actual: Vec::new(),
        })
    }
    fn signature(&self, s: SymbolId) -> &Signature {
        &self.program.signatures[self.program.functions
            [self.program.symbols[s as usize].detail as usize]
            .signature as usize]
    }
    fn recognize(&mut self, s: SymbolId) -> bool {
        let symbol = &self.program.symbols[s as usize];
        if symbol.kind != SymbolKind::FunctionDefinition
            || symbol.metadata.facts.flags & (SF_NO_INLINE.0 | SF_REPLACEABLE.0) != 0
        {
            return false;
        }
        let sig = self.signature(s);
        let b = self.program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("a function definition has a body");
        if sig.boundary.arity != CAM_FIXED || sig.result.is_object() || b.layout.len() != 1 {
            return false;
        }
        let block = &b.blocks[b.layout[0] as usize];
        if block.first == kNoId || block.first == block.last {
            return false;
        }
        let call = &b.instructions[block.first as usize];
        let leave = &b.instructions[block.last as usize];
        if call.op != Opcode::Call
            || !call.ops[0].is(ValueKind::Symbol)
            || !is_function_kind(self.program.symbols[call.ops[0].index as usize].kind)
            || call.flags & (IF_SIGNATURE.0 | IF_COPY_ELISION.0) != 0
            || call.next != block.last
            || leave.op != Opcode::Return
            || call.r#type != sig.result
            || leave.r#type != sig.result
        {
            return false;
        }
        if if sig.result.kind() == TypeKind::Void {
            !leave.ops[0].is(ValueKind::None)
        } else {
            leave.ops[0] != Value::temp(call.result)
        } {
            return false;
        }
        let target = self.signature(call.ops[0].index);
        if target.boundary.arity != CAM_FIXED
            || target.result != sig.result
            || call.extra_count != target.parameter_count
        {
            return false;
        }
        self.forwards[s as usize].call = block.first;
        true
    }
    fn argument(&self, b: &FunctionBody, value: Value) -> ForwardArgument {
        let mut result = ForwardArgument {
            value,
            literal: Literal { low: 0, high: 0 },
        };
        if value.is_literal() {
            result.literal = b.literals[value.index as usize];
        }
        result
    }
    fn resolve(&mut self, s: SymbolId) -> Result<bool, BadAlloc> {
        let b = self.program.functions[self.program.symbols[s as usize].detail as usize]
            .body
            .get()
            .expect("a recognized wrapper has a body");
        let call = &b.instructions[self.forwards[s as usize].call as usize];
        let next = call.ops[0].index;
        let compose = self.forwards[next as usize].state == ForwardState::Resolved;
        self.forwards[s as usize].target = if compose {
            self.forwards[next as usize].target
        } else {
            next
        };
        let target = *self.signature(self.forwards[s as usize].target);
        let own = *self.signature(s);
        if target.parameter_count > own.parameter_count {
            return Ok(false);
        }
        vector::reserve(
            &mut self.forwards[s as usize].arguments,
            target.parameter_count as usize,
        )?;
        for p in 0..target.parameter_count {
            let mut a;
            if !compose {
                a = self.argument(b, b.operands[call.extra_first.wrapping_add(p) as usize]);
            } else {
                a = self.forwards[next as usize].arguments[p as usize];
                if a.value.is(ValueKind::Temp) {
                    a = self.argument(
                        b,
                        b.operands[call.extra_first.wrapping_add(a.value.index) as usize],
                    );
                }
            }
            let r#type = self.program.parameter_list(&target)[p as usize].r#type;
            if a.value.is(ValueKind::Temp) {
                if a.value.index >= b.parameter_count
                    || r#type.is_object()
                    || self.program.parameter_list(&own)[a.value.index as usize].r#type != r#type
                {
                    return Ok(false);
                }
            } else if a.value.is_literal() {
                if r#type.is_object() {
                    return Ok(false);
                }
            } else if !a.value.is(ValueKind::Symbol) || !r#type.is_pointer() {
                return Ok(false);
            }
            vector::push(&mut self.forwards[s as usize].arguments, a)?;
        }
        Ok(true)
    }
    fn resolve_chains(&mut self) -> Result<(), BadAlloc> {
        let mut chain = Vec::new();
        for s in 0..self.forwards.len() as u32 {
            if self.forwards[s as usize].call == kNoId
                || self.forwards[s as usize].state != ForwardState::Unseen
            {
                continue;
            }
            let mut at = s;
            while self.forwards[at as usize].call != kNoId
                && self.forwards[at as usize].state == ForwardState::Unseen
            {
                self.forwards[at as usize].state = ForwardState::Visiting;
                vector::push(&mut chain, at)?;
                at = self.program.functions[self.program.symbols[at as usize].detail as usize]
                    .body
                    .get()
                    .expect("a recognized wrapper has a body")
                    .instructions[self.forwards[at as usize].call as usize]
                    .ops[0]
                    .index;
            }
            let cycle = self.forwards[at as usize].state == ForwardState::Visiting;
            while !chain.is_empty() {
                at = *chain.last().unwrap();
                chain.pop();
                self.forwards[at as usize].state = if !cycle && self.resolve(at)? {
                    ForwardState::Resolved
                } else {
                    ForwardState::Rejected
                };
            }
        }
        Ok(())
    }
    fn rewrite_in(
        program: &Program,
        forwards: &[ForwardCall],
        actual: &mut Vec<Value>,
        b: &mut FunctionBody,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let call = b.instructions[id as usize];
        if call.op != Opcode::Call
            || !call.ops[0].is(ValueKind::Symbol)
            || call.flags & (IF_SIGNATURE.0 | IF_COPY_ELISION.0) != 0
        {
            return Ok(false);
        }
        let callee = call.ops[0].index;
        let forward = &forwards[callee as usize];
        if forward.state != ForwardState::Resolved || forward.target == callee {
            return Ok(false);
        }
        let sig = program.signatures[program.functions
            [program.symbols[callee as usize].detail as usize]
            .signature as usize];
        if call.extra_count != sig.parameter_count || call.r#type != sig.result {
            return Ok(false);
        }
        actual.clear();
        for a in &forward.arguments {
            let mut value = a.value;
            if value.is(ValueKind::Temp) {
                // resolve restricted this temp to the wrapper's parameters.
                let parameter =
                    program.parameters[sig.first_parameter as usize + value.index as usize];
                value = b.operands[call.extra_first.wrapping_add(value.index) as usize];
                if value.is(ValueKind::Temp) {
                    if b.temps[value.index as usize].r#type != parameter.r#type {
                        return Ok(false);
                    }
                } else if !(value.is_literal()
                    || (value.is(ValueKind::Symbol) && parameter.r#type.is_pointer()))
                {
                    return Ok(false);
                }
                if parameter.metadata.pass != PPM_DIRECT
                    && !(value.is(ValueKind::Symbol)
                        || (value.is(ValueKind::Temp)
                            && b.temps[value.index as usize].r#type.is_pointer()))
                {
                    return Ok(false);
                }
            }
            vector::push(actual, value)?;
        }
        for p in 0..actual.len() {
            let a = forward.arguments[p];
            if a.value.is_literal() {
                actual[p] = literal_value(b, a.value.kind, a.value.float_kind, a.literal)?;
            }
            b.operands[call.extra_first as usize + p] = actual[p];
        }
        b.instructions[id as usize].ops[0] = Value::symbol(forward.target);
        b.instructions[id as usize].extra_count = actual.len() as u32;
        if actual.is_empty() {
            b.instructions[id as usize].extra_first = 0;
        }
        Ok(true)
    }

    fn rewrite_body(
        program: &Program,
        forwards: &[ForwardCall],
        actual: &mut Vec<Value>,
        b: &mut FunctionBody,
    ) -> Result<u64, BadAlloc> {
        let mut forwarded = 0u64;
        for at in 0..b.layout.len() {
            let block = b.layout[at];
            let mut i = b.blocks[block as usize].first;
            while i != kNoId {
                let Some(next) = ({
                    let instructions = InstructionWindow::new(b);
                    let mut found = None;
                    while let Some(inst) = instructions.link(i) {
                        if inst.op == Opcode::Call
                            && inst.ops[0].is(ValueKind::Symbol)
                            && inst.flags & (IF_SIGNATURE.0 | IF_COPY_ELISION.0) == 0
                        {
                            found = Some(inst.next);
                            break;
                        }
                        i = inst.next;
                    }
                    found
                }) else {
                    break;
                };
                if Self::rewrite_in(program, forwards, actual, b, i)? {
                    forwarded = forwarded.wrapping_add(1);
                }
                i = next;
            }
        }
        Ok(forwarded)
    }

    fn run(&mut self, stats: &mut OptimizerStats, threads: Threads) -> Result<bool, BadAlloc> {
        let mut any = false;
        let count = self.program.symbols.len();
        for s in 0..count as u32 {
            any = self.recognize(s) || any;
        }
        if !any {
            return Ok(false);
        }
        self.resolve_chains()?;
        let details: Vec<usize> = self
            .program
            .symbols
            .iter()
            .filter_map(|sym| {
                (sym.kind == SymbolKind::FunctionDefinition).then_some(sym.detail as usize)
            })
            .collect();
        let par_threads = threads.for_load(details.len(), THREAD_LOAD);
        let mut total_forwarded = 0u64;
        if par_threads == Threads::ONE {
            for &detail in &details {
                let owner = mem::take(&mut self.program.functions[detail].body);
                let mut guard = RestoreForwardBody {
                    forwarding: self,
                    detail,
                    owner,
                };
                let b = guard
                    .owner
                    .get_mut()
                    .expect("a function definition has a body");
                let CallForwarding {
                    program,
                    forwards,
                    actual,
                } = &mut *guard.forwarding;
                total_forwarded =
                    total_forwarded.wrapping_add(Self::rewrite_body(program, forwards, actual, b)?);
            }
        } else {
            const CHUNK: usize = 32;
            let bodies: Vec<Mutex<NullableOwned<FunctionBody>>> = details
                .iter()
                .map(|&detail| Mutex::new(mem::take(&mut self.program.functions[detail].body)))
                .collect();
            let chunks = details.len().div_ceil(CHUNK);
            let weights: Vec<u32> = (0..chunks)
                .map(|c| {
                    let start = c * CHUNK;
                    let end = (start + CHUNK).min(details.len());
                    let mut sum = 0u32;
                    for slot in &bodies[start..end] {
                        let guard = slot.lock().unwrap_or_else(PoisonError::into_inner);
                        sum = sum
                            .saturating_add(guard.get().map_or(0, |b| b.instructions.len() as u32));
                    }
                    sum
                })
                .collect();
            let program: &Program = self.program;
            let forwards: &[ForwardCall] = &self.forwards;
            let res = in_order_weighted(
                par_threads,
                chunks,
                &weights,
                Vec::new,
                |actual: &mut Vec<Value>, chunk, out: &mut Option<Result<u64, BadAlloc>>| {
                    let start = chunk * CHUNK;
                    let end = (start + CHUNK).min(details.len());
                    let mut count = 0u64;
                    for slot in &bodies[start..end] {
                        let mut guard = slot.lock().unwrap_or_else(PoisonError::into_inner);
                        let b = guard.get_mut().expect("a function definition has a body");
                        match Self::rewrite_body(program, forwards, actual, b) {
                            Ok(c) => count = count.wrapping_add(c),
                            Err(e) => {
                                *out = Some(Err(e));
                                return;
                            }
                        }
                    }
                    *out = Some(Ok(count));
                },
                |_chunk, out| {
                    if let Some(res) = out.take() {
                        total_forwarded = total_forwarded.wrapping_add(res?);
                    }
                    Ok(())
                },
            );
            for (&detail, slot) in details.iter().zip(bodies) {
                self.program.functions[detail].body =
                    slot.into_inner().unwrap_or_else(PoisonError::into_inner);
            }
            res?;
        }
        if total_forwarded != 0 {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.calls_forwarded = stats.calls_forwarded.wrapping_add(total_forwarded);
            }
            #[cfg(feature = "telemetry-off")]
            stats.calls_forwarded.add_value(total_forwarded);
        }
        Ok(total_forwarded != 0)
    }
}

pub fn forward_calls(program: &mut Program, stats: &mut OptimizerStats) -> Result<bool, BadAlloc> {
    forward_calls_on_threads(program, stats, Threads::ONE)
}

pub fn forward_calls_on_threads(
    program: &mut Program,
    stats: &mut OptimizerStats,
    threads: Threads,
) -> Result<bool, BadAlloc> {
    let mut forwarding = CallForwarding::new(program)?;
    forwarding.run(stats, threads)
}
