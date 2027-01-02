//! What Microsoft's runtime and linker expect of an object: linker directives,
//! and initializers that share the fate of a variable's COMDAT.
use super::ast_types_h::Initializer;
use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, FunctionLoweringScope, Place};
use super::ir_symbol_model_h::{
    GSM_READONLY, GSM_THREAD_LOCAL, LLM_C, SBM_INTERNAL, SBM_STRONG, SBM_WEAK, SF_OBJECT_ROOT,
};
use super::lowir_instruction_h::{Constant, Literal, SymbolId, Value, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::{Global, Signature, SymbolKind};
use super::lowir_types_h::{ComparePredicate, GlobalInit, Type, TypeKind, ValueKind};
use super::program_lowering_h::{EntryVariant, ProgramLowering, UnitLowering};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::windows_runtime;
use crate::compat::byte_string::ByteString;
use crate::compat::node::RefNode;

/// A global of no type: its items or its initial address give its contents.
fn untyped_global(init: GlobalInit) -> Global {
    Global {
        typed: false,
        r#type: Type::scalar(TypeKind::Void),
        init,
        constant: Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        addend: 0,
        first_item: 0,
        item_count: 0,
    }
}

impl ProgramLowering<'_> {
    /// The name of `symbol` in the object.
    pub(super) fn object_spelling(&self, symbol: SymbolId) -> Result<ByteString, SymbolFailure> {
        let entry = self.program_.symbol(symbol as usize);
        let name = match entry.metadata.object {
            0 => entry.name,
            object => object,
        };
        Ok(self
            .program_
            .spelling_bytes_with(name, ByteString::from_bytes)?)
    }

    /// Adds the option `text` to those the object states for the linker.
    pub(super) fn linker_directive(&self, text: &[u8]) {
        // Spaced on both sides: the options before it may end without one.
        self.program_.add_linker_option(b" ");
        self.program_.add_linker_option(text);
        self.program_.add_linker_option(b" ");
    }

    /// A new function of no parameters that only this object calls.
    pub(super) fn internal_procedure(&self, spelling: &[u8]) -> Result<SymbolId, SymbolFailure> {
        let symbol = self.new_symbol(spelling)?;
        let signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: self.program_.c_boundary(),
        };
        let signature = self.program_.add_signature(&signature)?;
        self.program_
            .declare_function(symbol, SymbolKind::FunctionDefinition, signature)?;
        self.program_
            .set_symbol_binding(symbol as usize, SBM_INTERNAL);
        Ok(symbol)
    }

    /// A pointer in `section` to `function`, kept or dropped with `owner`.
    pub(super) fn associated_pointer(
        &self,
        section: &[u8],
        function: SymbolId,
        owner: SymbolId,
    ) -> Result<SymbolId, SymbolFailure> {
        let name = self.program_.spelling_bytes_with(
            self.program_.symbol(function as usize).name,
            ByteString::from_bytes,
        )?;
        let spelling = ByteString::concat(b"__cppgm_pointer", name.as_bytes())?;
        let symbol = self.new_symbol(spelling.as_bytes())?;
        let mut global = untyped_global(GlobalInit::Address);
        global.typed = true;
        global.r#type = self.program_.pointer_type();
        global.address = function;
        self.program_
            .declare_global(symbol, SymbolKind::GlobalDefinition, &global)?;
        let section = self.intern_bytes(section)?;
        self.program_
            .set_lifetime_symbol_metadata(symbol, section, SBM_INTERNAL, SF_OBJECT_ROOT.0);
        self.program_
            .set_symbol_storage(symbol as usize, GSM_READONLY);
        self.program_.set_symbol_association(symbol, owner);
        Ok(symbol)
    }

    /// The directive that makes the runtime run the pointers of `.CRT$XDU`.
    pub(super) fn msvc_dynamic_tls(&self) -> Result<(), SymbolFailure> {
        if !self.ms_program_.msvc_tls_include_.get() {
            self.ms_program_.msvc_tls_include_.set(true);
            let option = ["/include:", windows_runtime::DYNAMIC_TLS_CALLBACK].concat();
            self.linker_directive(option.as_bytes());
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    /// The initializer of a variable that several objects may define. The
    /// linker keeps the pointer to it of one of them, so it needs no guard.
    pub(super) fn msvc_unordered_initializer(
        &self,
        global: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        stages: (bool, bool),
    ) -> Result<(), SymbolFailure> {
        let name = self.object_spelling(global)?;
        let spelling = ByteString::concat(b"__cppgm_init__", name.as_bytes())?;
        let function = self.internal_procedure(spelling.as_bytes())?;
        self.name_initializer(function, variable)?;
        {
            let scope = FunctionLoweringScope::new(self, function, None, EntryVariant::Complete)?;
            let body = scope.lowering();
            body.lower_unordered_initializer(
                (global, kNoId),
                kNoId,
                variable,
                initializer,
                location,
                stages,
            )?;
            body.finish_initializer()?;
        }
        self.release_definition(function)?;
        let pointer = self.associated_pointer(b".CRT$XCU", function, global)?;
        self.name_initializer_pointer(pointer, global)?;
        let directive = ByteString::concat(b"/INCLUDE:", name.as_bytes())?;
        self.linker_directive(directive.as_bytes());
        Ok(())
    }

    /// Microsoft's thread-local initialization. The unit's ordered initializers
    /// run from `.CRT$XDU` as each thread starts, and an inline or template
    /// variable has a pointer of its own there.
    pub(super) fn msvc_thread_local_initialization(
        &self,
        global: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        dynamic: bool,
    ) -> Result<(), EmissionFailure> {
        let weak = self.program_.symbol(global as usize).metadata.facts.binding == SBM_WEAK;
        let name = self.object_spelling(global)?;
        let spelling = ByteString::concat(b"__cppgm_tls_init__", name.as_bytes())
            .map_err(SymbolFailure::from)?;
        let init = self.internal_procedure(spelling.as_bytes())?;
        {
            let scope = FunctionLoweringScope::new(self, init, None, EntryVariant::Complete)?;
            scope.lowering().lower_thread_local_initializer(
                global,
                kNoId,
                variable,
                initializer,
                location,
                dynamic,
            )?;
        }
        self.release_definition(init)?;
        let mut check = kNoId;
        if weak {
            self.associated_pointer(b".CRT$XDU", init, global)?;
            self.msvc_dynamic_tls()?;
        } else {
            self.thread_local_inits_
                .push(init)
                .map_err(SymbolFailure::from)?;
            self.unit_thread_local_init()?;
            check = self.msvc_tls_check()?;
        }
        let wrapper = self.thread_local_wrapper_symbol(global, variable, true)?;
        if !self.thread_local_wrapper_complete(wrapper) {
            {
                let scope =
                    FunctionLoweringScope::new(self, wrapper, None, EntryVariant::Complete)?;
                scope.lowering().lower_thread_local_wrapper(check, global)?;
            }
            self.release_definition(wrapper)?;
        }
        Ok(())
    }

    /// A thread-local variable of the runtime or a function of it.
    fn runtime_symbol(&self, name: &[u8]) -> Result<SymbolId, SymbolFailure> {
        let spelling = ByteString::concat(b"__cppgm_runtime", name)?;
        let symbol = self.external_symbol(name, spelling.as_bytes())?;
        Ok(symbol)
    }

    fn declared(&self, symbol: SymbolId, name: &[u8]) -> Result<(), SymbolFailure> {
        self.program_.set_symbol_linkage(symbol as usize, LLM_C);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = self.intern_bytes(name)?;
        self.program_.set_symbol_object(symbol as usize, object);
        Ok(())
    }

    /// The function that runs this thread's initializers if the thread began
    /// before the image was loaded, called before an access that needs them.
    pub(super) fn msvc_tls_check(&self) -> Result<SymbolId, EmissionFailure> {
        if self.ms_program_.msvc_tls_check_.get() != kNoId {
            return Ok(self.ms_program_.msvc_tls_check_.get());
        }
        let guard = self.runtime_symbol(b"__tls_guard")?;
        if self.program_.symbol(guard as usize).kind == SymbolKind::Unresolved {
            let mut global = untyped_global(GlobalInit::None);
            global.typed = true;
            global.r#type = Type::scalar(TypeKind::I8);
            self.program_
                .declare_global(guard, SymbolKind::GlobalDeclaration, &global)
                .map_err(SymbolFailure::from)?;
            self.declared(guard, b"__tls_guard")?;
            self.program_
                .set_symbol_storage(guard as usize, GSM_THREAD_LOCAL);
        }
        let demand = self.runtime_symbol(windows_runtime::TLS_ON_DEMAND_INIT)?;
        if self.program_.symbol(demand as usize).kind == SymbolKind::Unresolved {
            let signature = Signature {
                first_parameter: self.program_.parameters_len() as u32,
                parameter_count: 0,
                result: Type::scalar(TypeKind::Void),
                boundary: self.program_.c_boundary(),
            };
            let signature = self
                .program_
                .add_signature(&signature)
                .map_err(SymbolFailure::from)?;
            self.program_
                .declare_function(demand, SymbolKind::FunctionDeclaration, signature)
                .map_err(SymbolFailure::from)?;
            self.declared(demand, windows_runtime::TLS_ON_DEMAND_INIT)?;
        }
        let check = self.internal_procedure(b"__cppgm_tls_check")?;
        self.ms_program_.msvc_tls_check_.set(check);
        {
            let scope = FunctionLoweringScope::new(self, check, None, EntryVariant::Complete)?;
            scope.lowering().lower_tls_check(guard, demand)?;
        }
        self.release_definition(check)?;
        Ok(check)
    }
}

impl<'u> FunctionLowering<'_, '_, 'u> {
    fn lower_tls_check(&self, guard: SymbolId, demand: SymbolId) -> Result<(), EmissionFailure> {
        let i8 = Type::scalar(TypeKind::I8);
        let mut flag: Place = crate::compat::zeroed::zeroed();
        flag.storage = Value::symbol(guard);
        let run = self.new_block(BlockKind::LocalStaticCtorRun)?;
        let done = self.new_block(BlockKind::LocalStaticCtorDone)?;
        let mut reached: Place = crate::compat::zeroed::zeroed();
        reached.storage = self.address_of(&flag)?;
        let zero = self.integer(i8, 0)?;
        let loaded = self.load(i8, &reached)?;
        let test = self.compare(ComparePredicate::Ne, i8, &loaded, &zero)?;
        self.branch(&test, done, run)?;
        self.place(run)?;
        self.builder_.call(
            Type::scalar(TypeKind::Void),
            Value::symbol(demand),
            &[],
            kNoId,
            0,
            0,
        )?;
        self.jump(done)?;
        self.place(done)?;
        self.finish_initializer()
    }
}
