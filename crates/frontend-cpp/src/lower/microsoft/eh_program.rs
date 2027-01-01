//! The symbols of Microsoft's unwind states, and the functions of their actions.
use super::ir_symbol_model_h::{DLL_IMPORT, ParameterMetadata, SBM_INTERNAL, SF_NO_INLINE};
use super::lowir_instruction_h::{Instruction, SymbolId};
use super::lowir_program_h::{Parameter, Signature, SymbolKind};
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind};
use super::microsoft_eh_outlining_cpp::{
    EhCall, Symbols, drop_idle_regions, frame_parameters, opens, plan, state_parameters,
    try_parameters,
};
use super::program_lowering_h::{LoweringError, ProgramLowering};
use super::seh_outlining_cpp::Draft;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::BadAlloc;

impl ProgramLowering<'_> {
    fn eh_declare(
        &self,
        name: &[u8],
        parameters: &[Type],
        definition: bool,
    ) -> Result<SymbolId, BadAlloc> {
        let spelled = self.intern_bytes(name)?;
        let symbol = self.program_.symbol_for(spelled)?;
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: parameters.len() as u32,
            result: Type::scalar(TypeKind::Void),
            boundary: self.program_.c_boundary(),
        };
        for (at, &r#type) in parameters.iter().enumerate() {
            let name = self.intern_bytes(format!("p{at}").as_bytes())?;
            self.program_.push_parameter(Parameter {
                name,
                r#type,
                metadata: ParameterMetadata::default(),
            })?;
        }
        let signature = self.program_.add_signature(&signature)?;
        let kind = if definition {
            SymbolKind::FunctionDefinition
        } else {
            SymbolKind::FunctionDeclaration
        };
        self.program_.declare_function(symbol, kind, signature)?;
        if definition {
            let symbol = symbol as usize;
            self.program_.set_symbol_binding(symbol, SBM_INTERNAL);
            // The exception tables name it through an operand of its parent.
            self.program_.or_symbol_flags(symbol, SF_NO_INLINE.0);
            self.program_
                .with_symbol_mut(symbol, |s| s.metadata.facts.no_optimize = true);
        }
        Ok(symbol)
    }

    fn eh_call(&self, symbol: SymbolId) -> EhCall {
        let name = self.program_.symbol(symbol as usize).name;
        self.program_
            .spelling_bytes_with(name, |spelled| match spelled {
                b"__cxa_begin_catch"
                | b"__cxa_end_catch"
                | b"__cxa_throw"
                | b"__cxa_rethrow"
                | b"__cxa_allocate_exception" => EhCall::Handler,
                b"cppgm_call_terminate" => EhCall::Terminate,
                b"__urc_eh_catch" => EhCall::Catch,
                b"__urc_eh_leave" => EhCall::Leave,
                _ => EhCall::Other,
            })
    }

    /// Takes the body `detail`, which has regions, without those in which
    /// nothing throws. If that is all of them, puts it back and returns `None`.
    fn busy_regions(&self, detail: usize) -> Option<Draft> {
        let body = self.program_.with_function_body_mut(detail, std::mem::take);
        let mut draft = Draft::open(body);
        let throws = |inst: &Instruction| {
            self.exceptions()
                && self
                    .program_
                    .with_program(|program| program.may_unwind(inst))
        };
        if drop_idle_regions(&mut draft, &throws) {
            return Some(draft);
        }
        let body = draft.finish(&draft.layout, false);
        self.program_
            .with_function_body_mut(detail, |own| *own = body);
        None
    }

    /// The actions of a body that still has its landing pads when it is
    /// released: one this compiler wrote, such as a variable's initializer.
    /// Its regions would reach the backend as Itanium's.
    pub(super) fn outline_released_eh(
        &self,
        symbol: SymbolId,
    ) -> Result<Vec<SymbolId>, SymbolFailure> {
        let definition = self.program_.symbol(symbol as usize);
        if definition.kind != SymbolKind::FunctionDefinition
            || definition.metadata.facts.no_optimize
            || !self.program_.has_function_body(definition.detail as usize)
        {
            return Ok(Vec::new());
        }
        let detail = definition.detail as usize;
        let guarded = self
            .program_
            .with_function_body_mut(detail, |body| body.instructions.iter().any(opens));
        // The parent of `__try` statements is `seh_outlining`'s alone.
        if !guarded || self.calls_any(detail, &[b"__urc_seh_try", b"__urc_seh_finally"]) {
            return Ok(Vec::new());
        }
        self.outline_microsoft_eh(symbol, 0)
    }

    fn calls_any(&self, detail: usize, names: &[&[u8]]) -> bool {
        let called: Vec<SymbolId> = self.program_.with_function_body_mut(detail, |body| {
            body.instructions
                .iter()
                .filter(|inst| inst.op == Opcode::Call && inst.ops[0].kind == ValueKind::Symbol)
                .map(|inst| inst.ops[0].index)
                .collect()
        });
        called.into_iter().any(|symbol| {
            let name = self.program_.symbol(symbol as usize).name;
            self.program_
                .spelling_bytes_with(name, |spelled| names.contains(&spelled))
        })
    }

    /// Makes the unwind actions of `parent`'s landing pads and returns them.
    pub(super) fn outline_microsoft_eh(
        &self,
        parent: SymbolId,
        location: u32,
    ) -> Result<Vec<SymbolId>, SymbolFailure> {
        let detail = self.program_.symbol(parent as usize).detail as usize;
        let guarded = self
            .program_
            .with_function_body_mut(detail, |body| body.instructions.iter().any(opens));
        let draft = guarded.then(|| self.busy_regions(detail)).flatten();
        let Some(draft) = draft else {
            // A rethrow needs no landing pad, and there is no `__cxa_rethrow`.
            let called: Vec<SymbolId> = self.program_.with_function_body_mut(detail, |body| {
                body.instructions
                    .iter()
                    .filter(|inst| inst.op == Opcode::Call && inst.ops[0].kind == ValueKind::Symbol)
                    .map(|inst| inst.ops[0].index)
                    .collect()
            });
            let rethrows = called
                .into_iter()
                .any(|at| self.eh_call(at) == EhCall::Handler);
            if rethrows {
                let message = c"unsupported for x86_64-pc-windows-msvc: `throw;`";
                return Err(LoweringError::new(location, message)?.into());
            }
            return Ok(Vec::new());
        };
        let mut names = [0; 3];
        for (name, spelled) in names.iter_mut().zip(["eh.slot", "eh.block", "eh.env"]) {
            *name = self.intern_bytes(spelled.as_bytes())?;
        }
        let fail = |message| -> Result<SymbolFailure, BadAlloc> {
            Ok(LoweringError::new(location, message)?.into())
        };
        // An imported function is only reached through a cell.
        let direct = |symbol: SymbolId| {
            self.program_.symbol(symbol as usize).metadata.facts.dll != DLL_IMPORT
        };
        let calls = |symbol| self.eh_call(symbol);
        let mut planned = match plan(draft, [names[0], names[1]], &calls, &direct) {
            Ok(planned) => planned,
            Err(message) => return Err(fail(message)?),
        };
        let pointer = self.program_.pointer_type();
        let mut symbols = Symbols {
            actions: Vec::new(),
            marks: Vec::new(),
            frame: 0,
            list: 0,
            handlers: Vec::new(),
            tries: 0,
            here: 0,
        };
        let mut made = Vec::new();
        for at in 0..planned.states.len() {
            let mark = format!("__urc_eh_state_{at}");
            symbols
                .marks
                .push(self.eh_declare(mark.as_bytes(), &[], false)?);
            if !planned.states[at].acts() {
                symbols.actions.push(0);
                continue;
            }
            if let Some(callee) = planned.states[at].calls() {
                symbols.actions.push(callee);
                continue;
            }
            let spelled = format!("__urc_eh${parent}${at}");
            let symbol = self.eh_declare(spelled.as_bytes(), &[pointer], true)?;
            self.program_
                .with_temporary_builder::<_, BadAlloc>(symbol, |_| Ok(()))?;
            let detail = self.program_.symbol(symbol as usize).detail as usize;
            let empty = self.program_.with_function_body_mut(detail, std::mem::take);
            let body = match planned.action(at, empty, names[1]) {
                Ok(body) => body,
                Err(message) => return Err(fail(message)?),
            };
            self.program_
                .with_function_body_mut(detail, |own| *own = body);
            symbols.actions.push(symbol);
            made.push(symbol);
        }
        for at in 0..planned.handlers.catches.len() {
            let spelled = format!("__urc_eh${parent}$catch{at}");
            let symbol = self.eh_declare(spelled.as_bytes(), &[pointer], true)?;
            self.program_
                .with_temporary_builder::<_, BadAlloc>(symbol, |_| Ok(()))?;
            let detail = self.program_.symbol(symbol as usize).detail as usize;
            let empty = self.program_.with_function_body_mut(detail, std::mem::take);
            let body = match planned.handler(at, empty) {
                Ok(body) => body,
                Err(message) => return Err(fail(message)?),
            };
            self.program_
                .with_function_body_mut(detail, |own| *own = body);
            symbols.handlers.push(symbol);
            made.push(symbol);
        }
        if !symbols.handlers.is_empty() {
            let count = symbols.handlers.len();
            let tries = format!("__urc_eh_tries.{count}");
            symbols.tries = self.eh_declare(tries.as_bytes(), &try_parameters(count), false)?;
            symbols.here = self.eh_declare(b"__urc_eh_here", &[], false)?;
        }
        let states = planned.states.len();
        if states != 0 {
            symbols.frame = self.eh_declare(b"__urc_eh_frame", &frame_parameters(), false)?;
        }
        let list = format!("__urc_eh_states.{states}");
        symbols.list = self.eh_declare(list.as_bytes(), &state_parameters(states), false)?;
        let handlers = symbols.handlers.clone();
        let body = planned.parent(&symbols, names);
        self.program_
            .with_function_body_mut(detail, |own| *own = body);
        self.program_
            .with_symbol_mut(parent as usize, |s| s.metadata.facts.no_optimize = true);
        // A body with states must stay its own function. One that nothing
        // names is still dropped, with its actions and handlers.
        self.program_
            .or_symbol_flags(parent as usize, SF_NO_INLINE.0);
        // A handler has regions and handlers of its own.
        for handler in handlers {
            made.extend(self.outline_microsoft_eh(handler, location)?);
        }
        Ok(made)
    }
}
