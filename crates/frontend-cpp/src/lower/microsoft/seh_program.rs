//! The symbols of `__try` statements, and the functions made of their parts.
use super::ir_symbol_model_h::{ParameterMetadata, SBM_INTERNAL, SF_NO_INLINE};
use super::lowir_instruction_h::SymbolId;
use super::lowir_program_h::{FunctionBody, Parameter, Signature, SymbolKind};
use super::lowir_types_h::{Type, TypeKind};
use super::program_lowering_cpp::ProgramFailure;
use super::program_lowering_h::{LoweringError, ProgramLowering};
use super::seh_outlining_cpp::{SehCall, SehRegion, SehSymbols, outline, stray_calls};
use crate::compat::BadAlloc;

impl ProgramLowering<'_> {
    fn seh_declare(
        &self,
        name: &[u8],
        parameters: &[Type],
        result: Type,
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
            result,
            boundary: self.program_.c_boundary(),
        };
        for (at, &r#type) in parameters.iter().enumerate() {
            let name = self.intern_bytes([b"p0".as_slice(), b"p1", b"p2"][at])?;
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
            self.program_.or_symbol_flags(symbol, SF_NO_INLINE.0);
            self.program_
                .with_symbol_mut(symbol, |s| s.metadata.facts.no_optimize = true);
        }
        Ok(symbol)
    }

    /// The function whose call marks where a filter's value is given;
    /// `outline_seh` turns it into the filter function's return.
    pub(super) fn seh_filter_marker(&self) -> Result<SymbolId, BadAlloc> {
        let value = [Type::scalar(TypeKind::I32)];
        let name = b"__urc_seh_filter";
        let symbol = self.seh_declare(name, &value, Type::scalar(TypeKind::Void), false)?;
        self.ms_program_.seh_filter_.set(Some(symbol));
        Ok(symbol)
    }

    fn seh_call(&self, symbol: SymbolId) -> SehCall {
        if self.ms_program_.seh_filter_.get() == Some(symbol) {
            return SehCall::Filter;
        }
        let name = self.program_.symbol(symbol as usize).name;
        self.program_
            .spelling_bytes_with(name, |spelled| match spelled {
                b"_exception_code" => SehCall::ExceptionCode,
                b"_exception_info" => SehCall::ExceptionInfo,
                b"_abnormal_termination" => SehCall::Abnormal,
                b"setjmp" | b"_setjmp" | b"_setjmpex" => SehCall::Setjmp,
                _ => SehCall::Other,
            })
    }

    fn body_of_new(&self, symbol: SymbolId) -> Result<FunctionBody, BadAlloc> {
        self.program_
            .with_temporary_builder::<_, BadAlloc>(symbol, |_| Ok(()))?;
        Ok(self.taken_body(symbol))
    }

    fn taken_body(&self, symbol: SymbolId) -> FunctionBody {
        let detail = self.program_.symbol(symbol as usize).detail as usize;
        self.program_.with_function_body_mut(detail, std::mem::take)
    }

    fn put_body(&self, symbol: SymbolId, body: FunctionBody) {
        let detail = self.program_.symbol(symbol as usize).detail as usize;
        self.program_
            .with_function_body_mut(detail, |own| *own = body);
    }

    /// Moves the parts of the `__try` statements of `parent` into functions,
    /// inner statements first, and returns those.
    pub(super) fn outline_seh(
        &self,
        parent: SymbolId,
        mut regions: Vec<SehRegion>,
        location: u32,
    ) -> Result<Vec<SymbolId>, ProgramFailure> {
        let detail = self.program_.symbol(parent as usize).detail as usize;
        let signature = self.program_.function_signature(detail);
        let result = self.program_.signature(signature as usize).result;
        let pointer = self.program_.pointer_type();
        let int = Type::scalar(TypeKind::I32);
        let void = Type::scalar(TypeKind::Void);
        let fail = |message| -> Result<ProgramFailure, BadAlloc> {
            Ok(LoweringError::new(location, message)?.into())
        };
        let mut made = Vec::new();
        for at in 0..regions.len() {
            let region = regions[at];
            let finally = region.handler == super::lowir_instruction_h::kNoId;
            let routine: &[u8] = if finally {
                b"__urc_seh_finally"
            } else {
                b"__urc_seh_try"
            };
            let runtime = self.seh_declare(routine, &[pointer; 3], int, false)?;
            let spelled = |part| format!("__urc_seh${parent}${at}${part}");
            let body = self.seh_declare(spelled("body").as_bytes(), &[pointer], int, true)?;
            let (first, returns, part) = if finally {
                (int, void, "finally")
            } else {
                (pointer, int, "filter")
            };
            let second = spelled(part);
            let second = self.seh_declare(second.as_bytes(), &[first, pointer], returns, true)?;
            let empty = [self.body_of_new(body)?, self.body_of_new(second)?];
            let mut names = [0; 3];
            for (name, spelled) in names.iter_mut().zip(["seh.slot", "seh.block", "seh.env"]) {
                *name = self.intern_bytes(format!("{spelled}{at}").as_bytes())?;
            }
            let symbols = SehSymbols {
                body,
                second,
                runtime,
            };
            let outlined = outline(
                self.taken_body(parent),
                &region,
                result,
                symbols,
                empty,
                names,
                &|symbol| self.seh_call(symbol),
            );
            let outlined = match outlined {
                Ok(outlined) => outlined,
                Err(message) => return Err(fail(message)?),
            };
            for later in &mut regions[at + 1..] {
                for block in [
                    &mut later.guard,
                    &mut later.body,
                    &mut later.second,
                    &mut later.handler,
                    &mut later.end,
                ] {
                    if let Some(&new) = outlined.blocks.get(block) {
                        *block = new;
                    }
                }
            }
            self.put_body(parent, outlined.parent);
            self.put_body(body, outlined.body);
            self.put_body(second, outlined.second);
            made.extend([body, second]);
        }
        for &symbol in made.iter().chain([&parent]) {
            let body = self.taken_body(symbol);
            let stray = stray_calls(&body, &|symbol| self.seh_call(symbol));
            self.put_body(symbol, body);
            if stray {
                return Err(fail(
                    c"GetExceptionCode, GetExceptionInformation or AbnormalTermination outside its \
                      place in a __try statement",
                )?);
            }
        }
        Ok(made)
    }
}
