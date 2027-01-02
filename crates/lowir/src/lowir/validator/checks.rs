use super::asm_model_h as asm;
use super::ir_symbol_model_h::{
    DLL_EXPORT, OC_RESULT_ADDRESS, OC_RESULT_AFTER_THIS, object_vector_bytes,
};
use super::lowir_argument_facts_h::*;
use super::lowir_assembly_h::*;
use super::lowir_assembly_validation_h::validate_assembly_module;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind, TempKind};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::lowir_validator_h::Diagnostic;
use super::target_model_h as target;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::threads::Threads;
use crate::compat::{BadAlloc, vector};
use std::ffi::CStr;
use urc_common::in_order::check_each;

/// How many instructions are worth a thread.
const INSTRUCTIONS: usize = 8_000;

const kPlacedBlock: u32 = 1;
const kHandlerBlock: u32 = 2;
const kCodeAddress: u32 = 4;

fn name_bytes(program: &Program, name: NameId) -> &[u8] {
    program.spelling_bytes(name)
}
/// A pointer parameter that states it holds the result's address is the
/// first of a `win64` signature.
fn result_address_problem(program: &Program, signature: &Signature) -> Option<&'static CStr> {
    let list = program.parameter_list(signature);
    for (index, parameter) in list.iter().enumerate() {
        let classes = parameter.metadata.classes;
        if !parameter.r#type.is_pointer()
            || classes != OC_RESULT_ADDRESS && classes != OC_RESULT_AFTER_THIS
        {
            continue;
        }
        if signature.boundary.convention != CCV_WIN64
            || index != 0
            || classes == OC_RESULT_AFTER_THIS && list.len() < 2
        {
            return Some(c"a result address is the first parameter of a win64 signature");
        }
    }
    None
}
fn cpu_query_declaration(program: &Program, symbol: &Symbol) -> bool {
    if symbol.kind != SymbolKind::FunctionDeclaration
        || symbol.metadata.tls_for != kNoId
        || program.functions[symbol.detail as usize].signature == kNoId
    {
        return false;
    }
    let xstate = symbol.metadata.facts.role == SR_XSTATE_QUERY;
    let count = if xstate { 1 } else { 3 };
    let signature =
        &program.signatures[program.functions[symbol.detail as usize].signature as usize];
    if signature.result.kind()
        != (if xstate {
            TypeKind::I64
        } else {
            TypeKind::Void
        })
        || signature.parameter_count != count
        || signature.boundary.arity != CAM_FIXED
        || signature.boundary.convention != CCV_DEFAULT
        || signature.boundary.effects != CFXM_DEFAULT
        || signature.boundary.returns != CRM_DEFAULT
        || signature.boundary.repeatable
        || signature.boundary.noalias_result
        || signature.boundary.result_classes != 0
    {
        return false;
    }
    for i in 0..count as usize {
        let parameter = &program.parameters[signature.first_parameter as usize + i];
        if parameter.r#type.kind()
            != (if !xstate && i == 2 {
                TypeKind::Ptr
            } else {
                TypeKind::I32
            })
            || parameter.metadata.pass != PPM_DIRECT
            || parameter.metadata.classes != 0
            || parameter.metadata.object_bytes != 0
            || parameter.metadata.below != 0
            || parameter.metadata.unkept
        {
            return false;
        }
    }
    true
}
fn is_bit_scan_type(r#type: Type) -> bool {
    matches!(r#type.kind(), TypeKind::I32 | TypeKind::U32 | TypeKind::I64)
}
fn is_bswap_type(r#type: Type) -> bool {
    matches!(
        r#type.kind(),
        TypeKind::I16 | TypeKind::U16 | TypeKind::I32 | TypeKind::U32 | TypeKind::I64
    )
}
fn misplaced_fact(inst: &Instruction) -> Option<&'static CStr> {
    if inst
        .limit()
        .is_some_and(|limit| !states_limit(inst.r#type, limit))
    {
        return Some(c"below requires a limit inside an integer type of 8 to 64 bits");
    }
    if inst.flags & IF_NONNULL.0 != 0 && (inst.op != Opcode::Copy || !inst.r#type.is_pointer()) {
        return Some(c"nonnull requires a pointer copy");
    }
    if inst.op == Opcode::Binary {
        let op = BinaryOp(inst.sub);
        let integer = inst.r#type.is_integer() && inst.r#type.kind() != TypeKind::I1;
        if (inst.flags & IF_NO_WRAP.0) != 0
            && !(integer
                && (op == BinaryOp::Add
                    || op == BinaryOp::Sub
                    || op == BinaryOp::Mul
                    || op == BinaryOp::Shl))
        {
            return Some(c"nowrap requires an integer add, sub, mul or shl");
        }
        if (inst.flags & IF_EXACT.0) != 0
            && !(integer
                && (op == BinaryOp::Mul
                    || op == BinaryOp::Div
                    || op == BinaryOp::UDiv
                    || op == BinaryOp::Shr
                    || op == BinaryOp::UShr))
        {
            return Some(c"exact requires an integer mul, div, udiv, shr or ushr");
        }
    }
    if inst.op == Opcode::Convert
        && (inst.flags & IF_EXACT.0) != 0
        && !(ConvertOp(inst.sub) == ConvertOp::Trunc && inst.r#type.is_integer())
    {
        return Some(c"exact requires a trunc to an integer type");
    }
    if (inst.op == Opcode::Load || inst.op == Opcode::Store) && (inst.flags & IF_TYPED.0) != 0 {
        let k = inst.r#type.kind();
        if !(inst.r#type.is_pointer()
            || ((inst.r#type.is_integer() || inst.r#type.is_float()) && k != TypeKind::I1))
        {
            return Some(c"typed requires a pointer, floating or byte-or-wider integer access");
        }
    }
    None
}
fn is_va_arg_type(r#type: Type) -> bool {
    matches!(
        r#type.kind(),
        TypeKind::I8
            | TypeKind::U8
            | TypeKind::I16
            | TypeKind::U16
            | TypeKind::I32
            | TypeKind::U32
            | TypeKind::I64
            | TypeKind::I128
            | TypeKind::F64
            | TypeKind::F80
            | TypeKind::Ptr
            | TypeKind::Obj
    )
}
fn is_valid_conversion(op: ConvertOp, to: Type, from: Type) -> bool {
    if to == from {
        return true;
    }
    let to_bits = integer_bits(to.kind());
    let from_bits = integer_bits(from.kind());
    let to_rank = float_rank(to.kind());
    let from_rank = float_rank(from.kind());
    match op {
        ConvertOp::SExt | ConvertOp::ZExt => to_bits != 0 && from_bits != 0 && to_bits > from_bits,
        ConvertOp::Trunc => to_bits != 0 && from_bits != 0 && to_bits < from_bits,
        ConvertOp::SIToFP | ConvertOp::UIToFP => to_rank != 0 && from_bits != 0,
        ConvertOp::FPToSI | ConvertOp::FPToUI => to_bits != 0 && from_rank != 0,
        ConvertOp::FPExt => to_rank != 0 && from_rank != 0 && to_rank > from_rank,
        ConvertOp::FPTrunc => to_rank != 0 && from_rank != 0 && to_rank < from_rank,
        _ => false,
    }
}

const kNoOperand: u8 = 1 << ValueKind::None.0;
const kTempOperand: u8 = 1 << ValueKind::Temp.0;
const kSlotOperand: u8 = 1 << ValueKind::Slot.0;
const kSymbolOperand: u8 = 1 << ValueKind::Symbol.0;
const kBlockOperand: u8 = 1 << ValueKind::Block.0;
const kLiteralOperand: u8 = (1 << ValueKind::Integer.0) | (1 << ValueKind::Float.0);
const kValueOperand: u8 = kTempOperand | kSlotOperand | kSymbolOperand | kLiteralOperand;
const kStorageOperand: u8 =
    kTempOperand | kSlotOperand | kSymbolOperand | (1 << ValueKind::Integer.0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExtraOperands {
    None,
    Values,
    Symbols,
    Blocks,
    PhiPairs,
    CasePairs,
}
struct OperandRule {
    ops: [u8; 3],
    extra: ExtraOperands,
    sub_limit: u8,
}

const kOperandRules: [OperandRule; kOpcodeCount as usize] = [
    OperandRule {
        ops: [kLiteralOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Const
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Copy
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::PhiPairs,
        sub_limit: 1,
    }, // Phi
    OperandRule {
        ops: [kSlotOperand | kSymbolOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Addr
    OperandRule {
        ops: [kStorageOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Load
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // AtomicLoad
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: IPK_FIELD.0 + 1,
    }, // Index
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: kUnaryOpCount as u8,
    }, // Unary
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: kBinaryOpCount as u8,
    }, // Binary
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: kComparePredicateCount as u8,
    }, // Compare
    OperandRule {
        ops: [kValueOperand, kValueOperand, kValueOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Select
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: kConvertOpCount as u8,
    }, // Convert
    OperandRule {
        ops: [
            kValueOperand | kNoOperand,
            kValueOperand | kNoOperand,
            kValueOperand | kNoOperand,
        ],
        extra: ExtraOperands::None,
        sub_limit: kVectorOpCount as u8,
    }, // Vector
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // AtomicAddFetch
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // AtomicExchange
    OperandRule {
        ops: [kValueOperand, kValueOperand, kValueOperand],
        extra: ExtraOperands::None,
        sub_limit: kMemoryOrderCount as u8,
    }, // AtomicCompareExchange
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // VaArg
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // StackAlloc
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // StackSave
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // FrameAddress
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // ReadMxcsr
    OperandRule {
        ops: [kTempOperand | kSymbolOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::Values,
        sub_limit: 1,
    }, // Call
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Exception
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // ExceptionSelector
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::Values,
        sub_limit: 1,
    }, // Asm
    OperandRule {
        ops: [kValueOperand, kStorageOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Store
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // AtomicStore
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // AtomicThreadFence
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // AtomicSignalFence
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // VaStart
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // StackRestore
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // WriteMxcsr
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 64,
    }, // CopyObject
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 64,
    }, // ZeroInit
    OperandRule {
        ops: [kBlockOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // EhTry
    OperandRule {
        ops: [kBlockOperand | kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // EhCleanup
    OperandRule {
        ops: [kSymbolOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // EhCatch
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::Symbols,
        sub_limit: 1,
    }, // EhFilter
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // EhCatchAll
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // EhEnd
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Throw
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Resume
    OperandRule {
        ops: [kBlockOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Jump
    OperandRule {
        ops: [kValueOperand, kBlockOperand, kBlockOperand],
        extra: ExtraOperands::None,
        sub_limit: kBranchPredictionCount as u8,
    }, // Branch
    OperandRule {
        ops: [kValueOperand, kBlockOperand, kNoOperand],
        extra: ExtraOperands::CasePairs,
        sub_limit: 1,
    }, // Switch
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::Blocks,
        sub_limit: 1,
    }, // IndirectJump
    OperandRule {
        ops: [kValueOperand | kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Return
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // Unreachable
    OperandRule {
        ops: [kNoOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // MemorySize
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // MemoryGrow
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: BinaryOp::Div.0 + 1,
    }, // FenvBinary
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: kComparePredicateCount as u8,
    }, // FenvCompare
    OperandRule {
        ops: [kValueOperand, kValueOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: kComparePredicateCount as u8,
    }, // FenvCompareSignal
    OperandRule {
        ops: [kValueOperand, kNoOperand, kNoOperand],
        extra: ExtraOperands::None,
        sub_limit: kConvertOpCount as u8,
    }, // FenvConvert
    OperandRule {
        ops: [kValueOperand, kValueOperand, kValueOperand],
        extra: ExtraOperands::None,
        sub_limit: 1,
    }, // FusedMultiplyAdd
];

struct Validator<'a> {
    program_: &'a Program,
    diagnostic_: Diagnostic,
    threads_: Threads,
    /// Whether to look for names given twice, as only a parsed text has them.
    spellings_: bool,
    function_: SymbolId,
    inst_: InstId,
    body_: Option<&'a FunctionBody>,
    signature_: Option<&'a Signature>,
    position_: Vec<u32>,
    block_flags_: Vec<u32>,
    edges_: Vec<(BlockId, BlockId)>,
    pred_first_: Vec<u32>,
    preds_: Vec<BlockId>,
    fill_: Vec<u32>,
    marks_: Vec<u32>,
    mark_: u32,
    id_limit_: [u32; 8],
    name_marks_: Vec<u32>,
    name_epoch_: u32,
}

impl<'a> Validator<'a> {
    fn new(program: &'a Program, threads: Threads) -> Self {
        Self {
            program_: program,
            diagnostic_: Diagnostic::default(),
            threads_: threads,
            spellings_: false,
            function_: kNoId,
            inst_: kNoId,
            body_: None,
            signature_: None,
            position_: Vec::new(),
            block_flags_: Vec::new(),
            edges_: Vec::new(),
            pred_first_: Vec::new(),
            preds_: Vec::new(),
            fill_: Vec::new(),
            marks_: Vec::new(),
            mark_: 0,
            id_limit_: [0; 8],
            name_marks_: Vec::new(),
            name_epoch_: 0,
        }
    }
    fn is_operand(&self, value: Value, kinds: u8) -> bool {
        let kind = value.kind.0 as u32;
        // C++ promotes the byte mask to unsigned int before shifting.
        ((kinds as u32 >> kind) & 1) != 0
            && value.index < self.id_limit_[kind as usize]
            && (value.kind != ValueKind::Float || float_rank(value.float_kind) != 0)
    }
    fn fail(&mut self, message: &'static CStr, detail: NameId) -> bool {
        self.diagnostic_.message = Some(message);
        self.diagnostic_.detail = detail;
        self.diagnostic_.function = self.function_;
        self.diagnostic_.inst = self.inst_;
        false
    }
    /// Passes `valid` on, and what is wrong to `diagnostic`.
    fn report(
        &self,
        valid: Result<bool, StringError>,
        diagnostic: &mut Diagnostic,
    ) -> Result<bool, StringError> {
        if let Ok(false) = valid {
            *diagnostic = self.diagnostic_;
        }
        valid
    }
    fn run(&mut self) -> Result<bool, StringError> {
        if !self.program_.assembly.is_null() {
            let module = self.program_.assembly.get().unwrap();
            let mut error = None;
            if !crate::compat::cpp_try!(validate_assembly_module(module, &mut error))
                || !crate::compat::cpp_try!(validate_assembly_functions(self.program_, &mut error))
                || !validate_assembly_globals(self.program_, &mut error)
            {
                return Ok(self.fail(error.unwrap(), 0));
            }
            for definition in &module.templates {
                if definition.name >= self.program_.names.size()
                    || definition.location.file >= self.program_.names.size()
                {
                    return Ok(self.fail(c"invalid assembly name or source location", 0));
                }
            }
        }
        if !self.program_.assembly.is_null() {
            let module = self.program_.assembly.get().unwrap();
            for function in &module.functions {
                if !crate::compat::cpp_try!(
                    self.check_function(function.symbol, function.body.get())
                ) {
                    return Ok(false);
                }
            }
        }
        if !crate::compat::cpp_try!(self.check_symbols())
            || !crate::compat::cpp_try!(self.check_function_bindings())
        {
            return Ok(false);
        }
        let mut code_names = crate::compat::bit_vector::BitVector::new();
        crate::compat::cpp_try!(code_names.resize(self.program_.symbols.len(), false));
        // The labels come after the functions, but a wrong one before the
        // function that fails is the first error.
        let failed = crate::compat::cpp_try!(
            self.first_failure(|validator, symbol| validator.check_function(symbol, None))
        );
        let failure = self.diagnostic_;
        self.inst_ = kNoId;
        for symbol in 0..self.program_.symbols.len() as u32 {
            if self.program_.symbols[symbol as usize].kind != SymbolKind::FunctionDefinition {
                continue;
            }
            if failed == Some(symbol) {
                self.diagnostic_ = failure;
                return Ok(false);
            }
            self.function_ = symbol;
            let body = self.program_.functions
                [self.program_.symbols[symbol as usize].detail as usize]
                .body
                .get()
                .unwrap();
            for label in &body.code_labels {
                if label.symbol as usize >= code_names.len()
                    || code_names.get(label.symbol as usize)
                {
                    return Ok(self.fail(c"duplicate or invalid code label symbol", 0));
                }
                code_names.set(label.symbol as usize, true);
                let declaration = &self.program_.symbols[label.symbol as usize];
                if declaration.kind != SymbolKind::GlobalDeclaration
                    || declaration.metadata.facts.binding != SBM_INTERNAL
                    || declaration.metadata.facts.storage != GSM_DEFAULT
                    || !self.program_.globals[declaration.detail as usize].typed
                    || self.program_.globals[declaration.detail as usize].r#type
                        != Type::scalar(TypeKind::I8)
                {
                    return Ok(self.fail(c"code label requires an internal i8 declaration", 0));
                }
            }
        }
        Ok(true)
    }
    fn check_symbols(&mut self) -> Result<bool, BadAlloc> {
        let mut role_owner = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut role_owner,
            kSymbolRoleCount as usize,
            kNoId,
        ));
        // vector<bool>'s constructor allocates rounded machine words once.
        let mut wrapped = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut wrapped,
            self.program_.symbols.len().div_ceil(64),
            0u64,
        ));
        for (id, symbol) in self.program_.symbols.iter().enumerate() {
            let metadata = &symbol.metadata;
            if symbol.kind == SymbolKind::Unresolved {
                return Ok(self.fail(c"undefined top-level symbol", symbol.name));
            }
            let function = is_function_kind(symbol.kind);
            if metadata.facts.role != SR_NONE {
                if is_global_role(metadata.facts.role) == function {
                    return Ok(self.fail(
                        if function {
                            c"invalid symbol role"
                        } else {
                            c"function role on global"
                        },
                        symbol.name,
                    ));
                }
                if is_singleton_role(metadata.facts.role)
                    && role_owner[metadata.facts.role.0 as usize] != kNoId
                {
                    return Ok(self.fail(c"duplicate singleton role", symbol.name));
                }
                role_owner[metadata.facts.role.0 as usize] = id as SymbolId;
                if metadata.facts.role == SR_ENTRY
                    && symbol.kind != SymbolKind::FunctionDefinition
                    && find_assembly_function(self.program_, id as u32).is_null()
                {
                    return Ok(self.fail(c"entry role requires a function definition", symbol.name));
                }
                if metadata.facts.role == SR_CPU_QUERY
                    && !cpu_query_declaration(self.program_, symbol)
                {
                    return Ok(self.fail(
                        c"cpu_query role requires an effectful void (i32, i32, ptr) declaration",
                        symbol.name,
                    ));
                }
                if metadata.facts.role == SR_XSTATE_QUERY
                    && !cpu_query_declaration(self.program_, symbol)
                {
                    return Ok(self.fail(
                        c"xstate_query role requires an effectful i64 (i32) declaration",
                        symbol.name,
                    ));
                }
            }
            if function && metadata.facts.storage != GSM_DEFAULT {
                return Ok(self.fail(c"storage metadata on non-global", symbol.name));
            }
            if let Some(problem) = self.section_problem(symbol) {
                return Ok(self.fail(problem, symbol.name));
            }
            if function && metadata.section != 0 && target::is_wasm(self.program_.target) {
                return Ok(self.fail(
                    c"a function's section requires a target with ELF or Mach-O objects",
                    symbol.name,
                ));
            }
            // On a global in a named section it names the variable the global
            // belongs to.
            if metadata.tls_for != kNoId && (function || metadata.section == 0) {
                let target = &self.program_.symbols[metadata.tls_for as usize];
                if !function {
                    return Ok(self.fail(c"tls_for metadata requires a function", symbol.name));
                }
                if !is_global_kind(target.kind) || target.metadata.facts.storage != GSM_THREAD_LOCAL
                {
                    return Ok(self.fail(c"tls_for target is not thread-local global", target.name));
                }
                if (wrapped[metadata.tls_for as usize / 64] & (1u64 << (metadata.tls_for % 64)))
                    != 0
                {
                    return Ok(self.fail(c"duplicate tls wrapper", target.name));
                }
                wrapped[metadata.tls_for as usize / 64] |= 1u64 << (metadata.tls_for % 64);
            }
        }
        let mut alias_seen = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut alias_seen,
            (self.program_.names.size() as usize).div_ceil(64),
            0u64,
        ));
        for alias in &self.program_.aliases {
            if (alias_seen[alias.object as usize / 64] & (1u64 << (alias.object % 64))) != 0 {
                return Ok(self.fail(c"duplicate object alias", alias.object));
            }
            alias_seen[alias.object as usize / 64] |= 1u64 << (alias.object % 64);
        }
        self.check_equivalent_entries()
    }
    /// What is wrong with the section of `symbol`. On WebAssembly a metadata
    /// global is part of a custom section, which holds bytes only. The name of
    /// the section can be empty.
    fn section_problem(&self, symbol: &Symbol) -> Option<&'static CStr> {
        let metadata = &symbol.metadata;
        let custom = target::is_wasm(self.program_.target)
            && matches!(metadata.facts.storage, GSM_METADATA | GSM_METADATA_STRINGS);
        if !custom {
            return None;
        }
        if symbol.kind != SymbolKind::GlobalDefinition {
            return Some(c"a custom section requires a definition");
        }
        let global = &self.program_.globals[symbol.detail as usize];
        let first = global.first_item as usize;
        let address = match global.init {
            GlobalInit::Address => true,
            GlobalInit::Data => self.program_.data_items[first..first + global.item_count as usize]
                .iter()
                .any(DataItem::has_address),
            _ => false,
        };
        address.then_some(c"a custom section cannot hold an address")
    }
    fn check_equivalent_entries(&mut self) -> Result<bool, BadAlloc> {
        if self.program_.equivalent_entries.is_empty() {
            return Ok(true);
        }
        let mut sources = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut sources,
            self.program_.symbols.len(),
            0u8,
        ));
        for &symbol in &self.program_.order {
            if symbol as usize >= sources.len() {
                return Ok(self.fail(c"invalid program order", 0));
            }
            sources[symbol as usize] = 2;
        }
        for entry in &self.program_.equivalent_entries {
            if entry.symbol as usize >= self.program_.symbols.len()
                || entry.target as usize >= self.program_.symbols.len()
            {
                return Ok(self.fail(c"invalid equivalent entry", 0));
            }
            let symbol = &self.program_.symbols[entry.symbol as usize];
            let target = &self.program_.symbols[entry.target as usize];
            if (sources[entry.symbol as usize] & sources[entry.target as usize] & 2) == 0 {
                return Ok(self.fail(c"equivalent entry is absent from the unit", symbol.name));
            }
            if entry.symbol == entry.target {
                return Ok(self.fail(c"equivalent entry targets itself", symbol.name));
            }
            if (sources[entry.symbol as usize] & 1) != 0 {
                return Ok(self.fail(c"duplicate equivalent entry", symbol.name));
            }
            sources[entry.symbol as usize] |= 1;
            if !self.program_.same_entry_abi(entry.symbol, entry.target) {
                return Ok(self.fail(c"incompatible equivalent entry ABI", symbol.name));
            }
            if ((symbol.metadata.facts.flags | target.metadata.facts.flags) & SF_REPLACEABLE.0) != 0
            {
                return Ok(self.fail(c"replaceable equivalent entry", symbol.name));
            }
        }
        for entry in &self.program_.equivalent_entries {
            if (sources[entry.target as usize] & 1) != 0 {
                return Ok(self.fail(
                    c"equivalent entry target is another entry",
                    self.program_.symbols[entry.symbol as usize].name,
                ));
            }
        }
        Ok(true)
    }
    fn check_function(
        &mut self,
        symbol: SymbolId,
        assembly_body: Option<&'a FunctionBody>,
    ) -> Result<bool, BadAlloc> {
        self.function_ = symbol;
        self.inst_ = kNoId;
        let function =
            &self.program_.functions[self.program_.symbols[symbol as usize].detail as usize];
        self.body_ = if assembly_body.is_some() {
            assembly_body
        } else {
            function.body.get()
        };
        self.signature_ = Some(&self.program_.signatures[function.signature as usize]);
        if !crate::compat::cpp_try!(self.check_layout())
            || !crate::compat::cpp_try!(self.check_targets())
        {
            return Ok(false);
        }
        let body = self.body_.unwrap();
        for label in &body.code_labels {
            if label.block as usize >= body.blocks.len()
                || self.block_flags_[label.block as usize] & kPlacedBlock == 0
            {
                return Ok(self.fail(c"code label names no placed block", 0));
            }
            let first = body.blocks[label.block as usize].first;
            if first != kNoId && body.instructions[first as usize].op == Opcode::Phi {
                return Ok(self.fail(c"addressed block cannot have phi inputs", 0));
            }
        }

        let mut temp = body.parameter_count;
        while (temp as usize) < body.temps.len() {
            if body.temps[temp as usize].def == kNoId {
                return Ok(self.fail(c"undefined temporary", body.temps[temp as usize].name));
            }
            temp = temp.wrapping_add(1);
        }
        for &block in &body.layout {
            let mut ordinary = false;
            let mut id = body.blocks[block as usize].first;
            while id != kNoId {
                self.inst_ = id;
                let inst = &body.instructions[id as usize];
                if inst.op == Opcode::Phi && ordinary {
                    return Ok(self.fail(c"phi instructions must precede ordinary instructions", 0));
                }
                ordinary = ordinary || inst.op != Opcode::Phi;
                if !self.check_instruction(id, inst, block) {
                    return Ok(false);
                }
                id = body.instructions[id as usize].next;
            }
        }
        self.inst_ = kNoId;
        if let Some(error) = crate::compat::cpp_try!(validate_argument_facts(
            self.program_,
            body,
            &mut self.inst_
        )) {
            return Ok(self.fail(error, 0));
        }
        Ok(true)
    }
    fn check_layout(&mut self) -> Result<bool, BadAlloc> {
        let body = self.body_.unwrap();
        if body.layout.is_empty() {
            return Ok(self.fail(c"function has no blocks", 0));
        }
        crate::compat::cpp_try!(vector::assign(&mut self.block_flags_, body.blocks.len(), 0,));
        crate::compat::cpp_try!(vector::assign(
            &mut self.position_,
            body.instructions.len(),
            kNoId,
        ));
        let mut position: u32 = 0;
        for &id in &body.layout {
            let block = &body.blocks[id as usize];
            if (self.block_flags_[id as usize] & kPlacedBlock) != 0 {
                return Ok(self.fail(c"duplicate block", block.name));
            }
            self.block_flags_[id as usize] |= kPlacedBlock;
            if block.last == kNoId
                || !self
                    .program_
                    .may_end_block(&body.instructions[block.last as usize])
            {
                return Ok(self.fail(c"block has no terminator", block.name));
            }
            let mut inst = block.first;
            while inst != block.last {
                self.position_[inst as usize] = position;
                position = position.wrapping_add(1);
                if is_terminator(body.instructions[inst as usize].op) {
                    self.inst_ = body.instructions[inst as usize].next;
                    return Ok(self.fail(c"instruction after terminator", 0));
                }
                inst = body.instructions[inst as usize].next;
            }
            self.position_[block.last as usize] = position;
            position = position.wrapping_add(1);
        }
        Ok(true)
    }
    fn check_links(&mut self) -> bool {
        if !self.check_target_types() {
            return false;
        }
        let symbols = self.program_.symbols.len() as u64;
        if !self.program_.linker_options.is_empty() && !target::is_msvc(self.program_.target) {
            return self.fail(c"linker options require Microsoft's target", 0);
        }
        for signature in &self.program_.signatures {
            let boundary = &signature.boundary;
            if signature.first_parameter as u64 + signature.parameter_count as u64
                > self.program_.parameters.len() as u64
                || boundary.arity.0 as u32 >= kCallArityModeCount
                || boundary.convention.0 as u32 >= kCallConventionCount
                || boundary.effects.0 as u32 >= kCallEffectsModeCount
                || boundary.unwind.0 as u32 >= kCallUnwindModeCount
                || boundary.returns.0 as u32 >= kCallReturnModeCount
            {
                return self.fail(c"invalid signature", 0);
            }
            if let Some(problem) = win64_problem(self.program_, signature) {
                return self.fail(problem, 0);
            }
            if let Some(problem) = result_address_problem(self.program_, signature) {
                return self.fail(problem, 0);
            }
            if boundary.repeatable && boundary.effects == CFXM_DEFAULT {
                return self.fail(
                    c"repeatable metadata requires readnone or readonly effects",
                    0,
                );
            }
            if boundary.returns == CRM_NONNULL && !signature.result.is_pointer() {
                return self.fail(c"nonnull return metadata requires a pointer result", 0);
            }
            if boundary.noalias_result && !signature.result.is_pointer() {
                return self.fail(c"noalias_result metadata requires a pointer result", 0);
            }
            if !valid_aggregate_shape(signature.result, boundary.result_shape) {
                return self.fail(c"invalid aggregate result shape", 0);
            }
            if object_vector_bytes(boundary.result_classes) != 0
                && !valid_object_classes(
                    signature.result,
                    boundary.result_classes,
                    self.program_.target,
                )
            {
                return self.fail(c"invalid wide vector result classes", 0);
            }
            // Parameters have already passed the source's range check.
            if !valid_this_return(self.program_, signature) {
                return self.fail(c"this_return requires a void boundary with a first pointer parameter on a supporting target", 0);
            }
            for i in 0..signature.parameter_count {
                let parameter =
                    &self.program_.parameters[signature.first_parameter as usize + i as usize];
                if !valid_parameter_shape(
                    parameter.r#type,
                    parameter.metadata.shape,
                    self.program_.target,
                ) {
                    return self.fail(c"invalid aggregate parameter shape", parameter.name);
                }
                if object_vector_bytes(parameter.metadata.classes) != 0
                    && (!valid_object_classes(
                        parameter.r#type,
                        parameter.metadata.classes,
                        self.program_.target,
                    ) || parameter.metadata.pass != PPM_DIRECT)
                {
                    return self.fail(c"invalid wide vector parameter classes", parameter.name);
                }
                if parameter.metadata.pass.0 as u32 >= kParamPassingModeCount
                    || parameter.metadata.alias.0 as u32 >= kParamAliasModeCount
                {
                    return self.fail(c"invalid parameter metadata", parameter.name);
                }
                if parameter.metadata.unkept && !parameter.r#type.is_pointer() {
                    return self.fail(c"unkept metadata requires ptr", parameter.name);
                }
                let limit = parameter.metadata.below;
                if limit != 0 && !states_limit(parameter.r#type, limit) {
                    return self.fail(
                        c"below requires a limit inside an integer type of 8 to 64 bits",
                        parameter.name,
                    );
                }
                if parameter.metadata.alias == PALM_READONLY && parameter.metadata.object_bytes == 0
                {
                    return self.fail(
                        c"readonly alias requires a number of object bytes",
                        parameter.name,
                    );
                }
                if parameter.metadata.alias == PALM_EXCLUSIVE_RESULT
                    && (i != 0
                        || !signature.result.is_void()
                        || !parameter.r#type.is_pointer()
                        || parameter.metadata.pass != PPM_INDIRECT_RESULT
                        || parameter.metadata.object_bytes == 0)
                {
                    return self.fail(
                        c"exclusive result alias requires bounded indirect result storage",
                        parameter.name,
                    );
                }
            }
        }
        for symbol in &self.program_.symbols {
            let metadata = &symbol.metadata;
            if symbol.name == 0 || symbol.name >= self.program_.names.size() {
                return self.fail(c"invalid symbol name", 0);
            }
            if metadata.object >= self.program_.names.size()
                || (metadata.object != 0 && name_bytes(self.program_, metadata.object).contains(&0))
            {
                return self.fail(c"invalid object name", symbol.name);
            }
            if metadata.section != 0 && name_bytes(self.program_, metadata.section).contains(&0) {
                return self.fail(c"invalid section name", symbol.name);
            }
            if metadata.facts.role.0 as u32 >= kSymbolRoleCount
                || metadata.facts.linkage.0 as u32 >= kLanguageLinkageModeCount
                || metadata.facts.binding.0 as u32 >= kSymbolBindingModeCount
                || metadata.facts.storage.0 as u32 >= kGlobalStorageModeCount
                || metadata.facts.visibility.0 as u32 >= kSymbolVisibilityCount
            {
                return self.fail(c"invalid symbol metadata", symbol.name);
            }
            if metadata.tls_for != kNoId && metadata.tls_for as u64 >= symbols {
                return self.fail(c"invalid tls_for target", symbol.name);
            }
            if (metadata.facts.flags & SF_REPLACEABLE.0) != 0 && metadata.facts.binding != SBM_WEAK
            {
                return self.fail(c"replaceable metadata requires binding=weak", symbol.name);
            }
            if metadata.facts.no_builtin && !is_function_kind(symbol.kind) {
                return self.fail(c"no_builtin metadata requires a function", symbol.name);
            }
            if metadata.facts.avx2 && !is_function_kind(symbol.kind) {
                return self.fail(c"avx2 metadata requires a function", symbol.name);
            }
            if metadata.facts.no_optimize && !is_function_kind(symbol.kind) {
                return self.fail(c"no_optimize metadata requires a function", symbol.name);
            }
            if metadata.facts.dll > DLL_EXPORT
                || metadata.facts.dll == DLL_EXPORT && metadata.facts.binding == SBM_INTERNAL
            {
                return self.fail(c"invalid dll metadata", symbol.name);
            }
            if is_function_kind(symbol.kind) {
                let signature = self.program_.functions[symbol.detail as usize].signature;
                if signature as usize >= self.program_.signatures.len()
                    && !(symbol.kind == SymbolKind::FunctionDeclaration && signature == kNoId)
                {
                    return self.fail(c"invalid function signature", symbol.name);
                }
            }
            if !is_global_kind(symbol.kind) {
                continue;
            }
            let global = &self.program_.globals[symbol.detail as usize];
            if (global.init == GlobalInit::Address && global.address as u64 >= symbols)
                || (global.init == GlobalInit::Data
                    && global.first_item as u64 + global.item_count as u64
                        > self.program_.data_items.len() as u64)
            {
                return self.fail(c"invalid global initializer", symbol.name);
            }
            if global.init == GlobalInit::Data && global.typed && !global.r#type.is_object() {
                return self.fail(
                    c"a structured global's storage type must be an object type",
                    symbol.name,
                );
            }
            let mut i = 0;
            while global.init == GlobalInit::Data && i < global.item_count {
                let item = &self.program_.data_items[global.first_item.wrapping_add(i) as usize];
                if item.has_address() && item.address as u64 >= symbols {
                    return self.fail(c"invalid global initializer", symbol.name);
                }
                if item.kind == DataItemKind::Prefix && (i != 0 || !item.r#type.is_pointer()) {
                    return self.fail(c"a prefix address is a global's first pointer", symbol.name);
                }
                i = i.wrapping_add(1);
            }
        }
        for alias in &self.program_.aliases {
            if alias.object == 0
                || alias.object >= self.program_.names.size()
                || alias.target as u64 >= symbols
            {
                return self.fail(c"invalid object alias", 0);
            }
            if name_bytes(self.program_, alias.object).contains(&0) {
                return self.fail(c"invalid object alias name", 0);
            }
        }
        for entry in &self.program_.equivalent_entries {
            if entry.symbol as u64 >= symbols || entry.target as u64 >= symbols {
                return self.fail(c"invalid equivalent entry", 0);
            }
        }
        true
    }
    fn check_function_bindings(&mut self) -> Result<bool, BadAlloc> {
        if self.program_.function_bindings.is_empty() {
            return Ok(true);
        }
        if !target::is_wasm(self.program_.target) {
            return Ok(self.fail(c"function bindings require a Wasm target", 0));
        }
        let mut imports = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut imports,
            self.program_.symbols.len(),
            0u8
        ));
        let mut exports = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut exports,
            self.program_.names.size() as usize,
            0u8
        ));
        for binding in &self.program_.function_bindings {
            if binding.symbol as usize >= self.program_.symbols.len()
                || binding.module >= self.program_.names.size()
                || binding.name >= self.program_.names.size()
                || (!binding.imported && binding.module != 0)
            {
                return Ok(self.fail(c"invalid function binding", 0));
            }
            let symbol = &self.program_.symbols[binding.symbol as usize];
            if !is_function_kind(symbol.kind)
                || self.program_.functions[symbol.detail as usize].signature == kNoId
            {
                return Ok(self.fail(
                    c"function binding requires a complete function signature",
                    symbol.name,
                ));
            }
            if binding.imported && symbol.kind != SymbolKind::FunctionDeclaration {
                return Ok(self.fail(
                    c"import binding requires a function declaration",
                    symbol.name,
                ));
            }
            let count = if binding.imported {
                &mut imports[binding.symbol as usize]
            } else {
                &mut exports[binding.name as usize]
            };
            let previous = *count;
            *count = count.wrapping_add(1);
            if previous != 0 {
                return Ok(self.fail(
                    if binding.imported {
                        c"duplicate function import"
                    } else {
                        c"duplicate function export name"
                    },
                    symbol.name,
                ));
            }
            for name in [binding.module, binding.name] {
                if name_bytes(self.program_, name).contains(&0) {
                    return Ok(self.fail(c"null byte in function binding name", symbol.name));
                }
            }
        }
        Ok(true)
    }
    fn check_target_types(&mut self) -> bool {
        if self.program_.target.0 as u32 >= target::kTargetCount {
            return self.fail(c"invalid target profile", 0);
        }
        let width = target::data_layout(self.program_.target).pointer_bytes;
        let valid = |r#type: Type| !r#type.is_pointer() || r#type.pointer_bytes() == width as u32;
        // One stays in the function that computes it.
        let wide = |r#type: Type| r#type.kind() == TypeKind::V256;
        if self.program_.signatures.iter().any(|s| wide(s.result))
            || self.program_.parameters.iter().any(|p| wide(p.r#type))
            || self.program_.globals.iter().any(|g| wide(g.r#type))
        {
            return self.fail(c"v256 is no parameter, result or global", 0);
        }
        for signature in &self.program_.signatures {
            if !valid(signature.result) {
                return self.fail(c"pointer result and target layout differ", 0);
            }
        }
        for parameter in &self.program_.parameters {
            if !valid(parameter.r#type) {
                return self.fail(c"pointer parameter and target layout differ", 0);
            }
        }
        for global in &self.program_.globals {
            if global.typed && !valid(global.r#type) {
                return self.fail(c"pointer global and target layout differ", 0);
            }
        }
        for item in &self.program_.data_items {
            if (item.kind == DataItemKind::Scalar || item.has_address()) && !valid(item.r#type) {
                return self.fail(c"pointer data and target layout differ", 0);
            }
        }
        for function in &self.program_.functions {
            if function.body.is_null() {
                continue;
            }
            let body = function.body.get().unwrap();
            if body.pointer_bytes != width {
                return self.fail(c"function body and target layout differ", 0);
            }
            for temp in &body.temps {
                if !valid(temp.r#type) {
                    return self.fail(c"pointer temporary and target layout differ", 0);
                }
            }
            for slot in &body.slots {
                if wide(slot.r#type) {
                    return self.fail(c"v256 is no type of a slot", 0);
                }
                if !valid(slot.r#type) {
                    return self.fail(c"pointer slot and target layout differ", 0);
                }
            }
            for inst in &body.instructions {
                if !valid(inst.r#type)
                    || (is_conversion(inst.op) && !valid(convert_source_type(inst)))
                {
                    return self.fail(c"pointer instruction and target layout differ", 0);
                }
            }
        }
        true
    }
    fn check_spellings(
        &mut self,
        count: u32,
        name_of: impl Fn(u32) -> NameId,
        message: &'static CStr,
    ) -> bool {
        self.name_epoch_ = self.name_epoch_.wrapping_add(1);
        for i in 0..count {
            let name = name_of(i);
            if name as usize >= self.name_marks_.len() {
                return self.fail(c"invalid name", 0);
            }
            if name != 0 && self.name_marks_[name as usize] == self.name_epoch_ {
                return self.fail(message, name);
            }
            self.name_marks_[name as usize] = self.name_epoch_;
        }
        true
    }
    fn check_construction(&mut self, spellings: bool) -> Result<bool, BadAlloc> {
        self.spellings_ = spellings;
        if !self.check_links() {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.name_marks_,
            self.program_.names.size() as usize,
            0,
        ));
        self.name_epoch_ = 0;
        if spellings && !self.program_.assembly.is_null() {
            let module = self.program_.assembly.get().unwrap();
            for definition in &module.templates {
                if definition.name >= self.program_.names.size() {
                    return Ok(self.fail(c"invalid assembly template name", 0));
                }
            }
            if !self.check_spellings(
                module.templates.len() as u32,
                |i| module.templates[i as usize].name,
                c"duplicate assembly template name",
            ) {
                return Ok(false);
            }
        }
        for signature in &self.program_.signatures {
            let program = self.program_;
            if !self.check_spellings(
                signature.parameter_count,
                |i| program.parameters[signature.first_parameter as usize + i as usize].name,
                c"duplicate parameter",
            ) {
                return Ok(false);
            }
        }
        let failed = crate::compat::cpp_try!(
            self.first_failure(|validator, symbol| Ok(validator.check_body_construction(symbol)))
        );
        self.function_ = kNoId;
        Ok(failed.is_none())
    }
    /// Checks each function definition with `check`, on several threads if
    /// there are. Returns the first that fails and keeps its diagnostic.
    fn first_failure(
        &mut self,
        check: impl Fn(&mut Validator<'a>, SymbolId) -> Result<bool, BadAlloc> + Sync,
    ) -> Result<Option<SymbolId>, BadAlloc> {
        let program = self.program_;
        let defined = |symbol: SymbolId| {
            program.symbols[symbol as usize].kind == SymbolKind::FunctionDefinition
        };
        let count = program.symbols.len();
        if self.threads_ == Threads::ONE {
            for symbol in (0..count as SymbolId).filter(|&symbol| defined(symbol)) {
                if !crate::compat::cpp_try!(check(self, symbol)) {
                    return Ok(Some(symbol));
                }
            }
            return Ok(None);
        }
        let (names, spellings) = (self.name_marks_.len(), self.spellings_);
        let state = || {
            let mut validator = Validator::new(program, Threads::ONE);
            validator.spellings_ = spellings;
            validator.name_marks_ = vec![0; names];
            validator
        };
        let checked = check_each(self.threads_, count, state, |validator, symbol| {
            let symbol = symbol as SymbolId;
            match !defined(symbol) || check(validator, symbol).map_err(Err)? {
                true => Ok(()),
                false => Err(Ok((symbol, validator.diagnostic_))),
            }
        });
        match checked {
            Ok(()) => Ok(None),
            Err(Ok((symbol, diagnostic))) => {
                self.diagnostic_ = diagnostic;
                Ok(Some(symbol))
            }
            Err(Err(error)) => Err(error),
        }
    }
    fn check_body_construction(&mut self, symbol: SymbolId) -> bool {
        self.function_ = symbol;
        self.body_ = self.program_.functions
            [self.program_.symbols[symbol as usize].detail as usize]
            .body
            .get();
        let body = self.body_.unwrap();
        if self.spellings_
            && (!self.check_spellings(
                body.temps.len() as u32,
                |i| {
                    if body.temps[i as usize].kind == TempKind::Plain {
                        body.temps[i as usize].name
                    } else {
                        0
                    }
                },
                c"duplicate temporary name",
            ) || !self.check_spellings(
                body.slots.len() as u32,
                |i| {
                    if body.slots[i as usize].kind == SlotKind::Plain {
                        body.slots[i as usize].name
                    } else {
                        0
                    }
                },
                c"duplicate slot",
            ) || !self.check_spellings(
                body.blocks.len() as u32,
                |i| {
                    if body.blocks[i as usize].kind == BlockKind::Plain {
                        body.blocks[i as usize].name
                    } else {
                        0
                    }
                },
                c"duplicate block",
            ))
        {
            return false;
        }
        let literals = body.literals.len() as u32;
        let limits = [
            1,
            body.temps.len() as u32,
            body.slots.len() as u32,
            self.program_.symbols.len() as u32,
            body.blocks.len() as u32,
            literals,
            literals,
        ];
        const _: () = assert!(7 == ValueKind::Float.0 as usize + 1);
        self.id_limit_[..limits.len()].copy_from_slice(&limits);
        for &block in &body.layout {
            if block as usize >= body.blocks.len() {
                return self.fail(c"undefined or invalid block target", 0);
            }
            let mut id = body.blocks[block as usize].first;
            while id != kNoId {
                self.inst_ = id;
                if !self.check_operands(id, &body.instructions[id as usize]) {
                    return false;
                }
                id = body.instructions[id as usize].next;
            }
        }
        self.inst_ = kNoId;
        true
    }
    fn check_operands(&mut self, id: InstId, inst: &Instruction) -> bool {
        let body = self.body_.unwrap();
        let rule = &kOperandRules[inst.op.0 as usize];
        for i in 0..3 {
            if !self.is_operand(inst.ops[i], rule.ops[i]) {
                return self.fail(c"invalid operand for the instruction", 0);
            }
        }
        if inst.extra_first as u64 + inst.extra_count as u64 > body.operands.len() as u64
            || (rule.extra == ExtraOperands::None && inst.extra_count != 0)
            || (rule.extra == ExtraOperands::CasePairs && !inst.extra_count.is_multiple_of(2))
        {
            return self.fail(c"invalid operand for the instruction", 0);
        }
        for i in 0..inst.extra_count {
            let kinds = if rule.extra == ExtraOperands::Values {
                kValueOperand
            } else if rule.extra == ExtraOperands::Symbols {
                kSymbolOperand
            } else if rule.extra == ExtraOperands::Blocks {
                kBlockOperand
            } else if rule.extra == ExtraOperands::CasePairs {
                if i % 2 == 0 {
                    kValueOperand
                } else {
                    kBlockOperand
                }
            } else {
                0xff
            };
            if !self.is_operand(body.operands[inst.extra_first as usize + i as usize], kinds) {
                return self.fail(c"invalid operand for the instruction", 0);
            }
        }
        if inst.sub >= rule.sub_limit
            || inst.order.0 as u32 >= kMemoryOrderCount
            || (inst.op == Opcode::Index && inst.index_bounds().0 as u32 >= kIndexBoundsCount)
            || inst.location as usize > body.locations.len()
            || ((inst.op == Opcode::CopyObject || inst.op == Opcode::ZeroInit)
                && inst.immediate == 0)
        {
            return self.fail(c"invalid instruction field", 0);
        }
        if (inst.flags & IF_SIGNATURE.0) != 0
            && (inst.op != Opcode::Call
                || inst.immediate as u64 >= self.program_.signatures.len() as u64)
        {
            return self.fail(c"invalid call signature", 0);
        }
        let defines = defines_value(inst.op) && (inst.op != Opcode::Call || !inst.r#type.is_void());
        if !defines {
            return inst.result == kNoId || self.fail(c"a void instruction has no result", 0);
        }
        if inst.result as usize >= body.temps.len() || body.temps[inst.result as usize].def != id {
            return self.fail(c"value instruction without its result temporary", 0);
        }
        let r#type = instruction_result_type(inst, self.program_.pointer_type());
        if r#type.is_void() {
            return self.fail(c"a void instruction has no result", 0);
        }
        if body.temps[inst.result as usize].r#type != r#type {
            return self.fail(
                c"result temporary type mismatch",
                body.temps[inst.result as usize].name,
            );
        }
        true
    }
    fn add_edge(&mut self, from: BlockId, target: Value) -> Result<bool, BadAlloc> {
        let body = self.body_.unwrap();
        if !target.is(ValueKind::Block)
            || target.index as usize >= body.blocks.len()
            || (self.block_flags_[target.index as usize] & kPlacedBlock) == 0
        {
            return Ok(self.fail(c"undefined or invalid block target", 0));
        }
        if self.marks_[target.index as usize] != self.mark_ {
            self.marks_[target.index as usize] = self.mark_;
            crate::compat::cpp_try!(vector::push(&mut self.edges_, (target.index, from)));
        }
        Ok(true)
    }
    fn check_targets(&mut self) -> Result<bool, BadAlloc> {
        let body = self.body_.unwrap();
        self.edges_.clear();
        for label in &body.code_labels {
            if label.block as usize >= body.blocks.len() {
                return Ok(self.fail(c"invalid code label block", 0));
            }
            self.block_flags_[label.block as usize] |= kCodeAddress;
        }
        crate::compat::cpp_try!(vector::assign(&mut self.marks_, body.blocks.len(), 0));
        self.mark_ = 0;
        for &block in &body.layout {
            self.mark_ = self.mark_.wrapping_add(1);
            let mut id = body.blocks[block as usize].first;
            while id != kNoId {
                self.inst_ = id;
                let inst = &body.instructions[id as usize];
                if inst.op == Opcode::EhTry
                    || (inst.op == Opcode::EhCleanup && !inst.ops[0].is(ValueKind::None))
                {
                    if !inst.ops[0].is(ValueKind::Block)
                        || (self.block_flags_[inst.ops[0].index as usize] & kPlacedBlock) == 0
                    {
                        return Ok(self.fail(c"undefined or invalid block target", 0));
                    }
                    self.block_flags_[inst.ops[0].index as usize] |= kHandlerBlock;
                } else if inst.op == Opcode::Jump
                    && !crate::compat::cpp_try!(self.add_edge(block, inst.ops[0]))
                    || inst.op == Opcode::Branch
                        && (!crate::compat::cpp_try!(self.add_edge(block, inst.ops[1]))
                            || !crate::compat::cpp_try!(self.add_edge(block, inst.ops[2])))
                {
                    return Ok(false);
                } else if inst.op == Opcode::Switch {
                    if !crate::compat::cpp_try!(self.add_edge(block, inst.ops[1])) {
                        return Ok(false);
                    }
                    let mut i = 1;
                    while i < inst.extra_count {
                        if !crate::compat::cpp_try!(self.add_edge(
                            block,
                            body.operands[inst.extra_first.wrapping_add(i) as usize],
                        )) {
                            return Ok(false);
                        }
                        i = i.wrapping_add(2);
                    }
                } else if inst.op == Opcode::IndirectJump {
                    if inst.extra_count == 0 {
                        return Ok(self.fail(c"indirect jump requires destinations", 0));
                    }
                    for k in 0..inst.extra_count {
                        let target = body.operands[inst.extra_first.wrapping_add(k) as usize];
                        if !crate::compat::cpp_try!(self.add_edge(block, target)) {
                            return Ok(false);
                        }
                        if self.block_flags_[target.index as usize] & kCodeAddress == 0 {
                            return Ok(self.fail(c"indirect destination has no code label", 0));
                        }
                    }
                }
                id = body.instructions[id as usize].next;
            }
        }
        self.inst_ = kNoId;
        crate::compat::cpp_try!(vector::assign(
            &mut self.pred_first_,
            body.blocks.len() + 1,
            0,
        ));
        for edge in &self.edges_ {
            let at = edge.0.wrapping_add(1) as usize;
            self.pred_first_[at] = self.pred_first_[at].wrapping_add(1);
        }
        for i in 1..self.pred_first_.len() {
            self.pred_first_[i] = self.pred_first_[i].wrapping_add(self.pred_first_[i - 1]);
        }
        crate::compat::cpp_try!(vector::assign(&mut self.preds_, self.edges_.len(), 0));
        crate::compat::cpp_try!(vector::assign_copy(
            &mut self.fill_,
            &self.pred_first_[..self.pred_first_.len() - 1],
        ));
        for edge in &self.edges_ {
            let at = self.fill_[edge.0 as usize];
            self.fill_[edge.0 as usize] = at.wrapping_add(1);
            self.preds_[at as usize] = edge.1;
        }
        Ok(true)
    }
    fn value_type(&self, value: Value, r#type: &mut Type) -> bool {
        match value.kind {
            ValueKind::Temp => {
                *r#type = self.body_.unwrap().temps[value.index as usize].r#type;
                true
            }
            ValueKind::Slot => {
                *r#type = self.body_.unwrap().slots[value.index as usize].r#type;
                true
            }
            ValueKind::Symbol => {
                *r#type = self.program_.pointer_type();
                true
            }
            _ => false,
        }
    }
    fn check_uses(&mut self, id: InstId, inst: &Instruction) -> bool {
        let body = self.body_.unwrap();
        // Raw extra pointer is indexed only when i >= 3, as in the source;
        // zero extras and phi do not materialize or validate a slice.
        let count = 3u32.wrapping_add(if inst.op == Opcode::Phi {
            0
        } else {
            inst.extra_count
        });
        for i in 0..count {
            let value = if i < 3 {
                inst.ops[i as usize]
            } else {
                body.operands[inst.extra_first as usize + (i - 3) as usize]
            };
            if !value.is(ValueKind::Temp) || value.index < body.parameter_count {
                continue;
            }
            let temp = &body.temps[value.index as usize];
            if self.position_[temp.def as usize] >= self.position_[id as usize] {
                return self.fail(c"undefined temporary", temp.name);
            }
        }
        true
    }
    fn check_assembly(&mut self, inst: &Instruction) -> bool {
        if self.program_.assembly.is_null() {
            return self.fail(c"invalid assembly template reference", 0);
        }
        let module = self.program_.assembly.get().unwrap();
        if inst.immediate as u64 >= module.templates.len() as u64 {
            return self.fail(c"invalid assembly template reference", 0);
        }
        let definition = &module.templates[inst.immediate as usize].base_;
        let body = self.body_.unwrap();
        if !inst.r#type.is_void() || inst.extra_count != definition.argument_count {
            return self.fail(
                c"assembly invocation argument count or effect type mismatch",
                0,
            );
        }
        if definition.properties & asm::AP_NORETURN != 0
            && (inst.next as usize >= body.instructions.len()
                || body.instructions[inst.next as usize].op != Opcode::Unreachable)
        {
            return self.fail(c"nonreturning assembly must be followed by unreachable", 0);
        }
        for i in 0..definition.operand_count {
            let operand = &module.operands[definition.first_operand.wrapping_add(i) as usize];
            let argument = |index: u32, expected: Type, pointer_value: bool| {
                if index == kNoId {
                    return true;
                }
                let value = body.operands[inst.extra_first.wrapping_add(index) as usize];
                let mut actual = Type::scalar(TypeKind::Void);
                if self.value_type(value, &mut actual) {
                    return actual == expected;
                }
                if value.kind == ValueKind::Integer {
                    return expected.is_integer()
                        || (pointer_value && expected.is_pointer())
                        || (expected.is_vector()
                            && body.literals[value.index as usize].low == 0
                            && body.literals[value.index as usize].high == 0);
                }
                value.kind == ValueKind::Float && value.float_kind == expected.kind()
            };
            if !argument(
                operand.base_.input,
                if operand.base_.input_storage {
                    self.program_.pointer_type()
                } else {
                    operand.r#type
                },
                !operand.base_.input_storage,
            ) || !argument(operand.base_.output, self.program_.pointer_type(), false)
            {
                return self.fail(c"assembly invocation argument type mismatch", 0);
            }
            if operand.base_.alternative_count != 0
                && module.alternatives[operand.base_.first_alternative as usize].locations
                    == asm::AL_LABEL
            {
                let value =
                    body.operands[inst.extra_first.wrapping_add(operand.base_.input) as usize];
                if value.kind != ValueKind::Integer
                    || body.literals[value.index as usize].high != 0
                    || body.literals[value.index as usize].low == 0
                    || body.literals[value.index as usize].low > 2147483647
                {
                    return self.fail(
                        c"assembly label requires a positive constant i32 exit tag",
                        0,
                    );
                }
            }
        }
        true
    }
    fn check_instruction(&mut self, id: InstId, inst: &Instruction, block: BlockId) -> bool {
        if !self.check_uses(id, inst) {
            return false;
        }
        if let Some(fact) = misplaced_fact(inst) {
            return self.fail(fact, 0);
        }
        if inst.r#type.kind() == TypeKind::V256 && !self.check_wide(inst) {
            return false;
        }
        let mut r#type = Type::scalar(TypeKind::Void);
        match inst.op {
            Opcode::IndirectJump => {
                if !self.value_type(inst.ops[0], &mut r#type) || !r#type.is_pointer() {
                    return self.fail(c"indirect jump requires a pointer", 0);
                }
                true
            }
            Opcode::Phi => self.check_phi(inst, block),
            Opcode::Unary => {
                if UnaryOp(inst.sub) == UnaryOp::IsConstant && !is_bit_scan_type(inst.r#type) {
                    return self.fail(c"invalid isconstant type", 0);
                }
                if UnaryOp(inst.sub) == UnaryOp::ByteSwap && !is_bswap_type(inst.r#type) {
                    return self.fail(c"invalid bswap type", 0);
                }
                if matches!(
                    UnaryOp(inst.sub),
                    UnaryOp::CountTrailingZeros
                        | UnaryOp::CountLeadingZeros
                        | UnaryOp::Tzcnt
                        | UnaryOp::Lzcnt
                ) && !is_bit_scan_type(inst.r#type)
                {
                    return self.fail(c"invalid ctz/clz type", 0);
                }
                if UnaryOp(inst.sub) == UnaryOp::CountOnes && !is_bit_scan_type(inst.r#type) {
                    return self.fail(c"invalid popcount type", 0);
                }
                if UnaryOp(inst.sub) == UnaryOp::Sqrt
                    && inst.r#type.kind() != TypeKind::F32
                    && inst.r#type.kind() != TypeKind::F64
                {
                    return self.fail(c"invalid sqrt type", 0);
                }
                if UnaryOp(inst.sub).rounds() {
                    if inst.r#type.kind() != TypeKind::F32 && inst.r#type.kind() != TypeKind::F64 {
                        return self.fail(c"rounding requires an f32 or an f64", 0);
                    }
                    let on = self.program_.target;
                    if !target::is_aarch64(on) && !target::is_wasm(on) {
                        return self.fail(c"rounding requires an AArch64 or WebAssembly target", 0);
                    }
                }
                true
            }
            Opcode::Compare => {
                for i in 0..2 {
                    if self.value_type(inst.ops[i], &mut r#type)
                        && r#type.kind() == TypeKind::I128
                        && r#type != inst.r#type
                    {
                        return self.fail(c"comparison operand type mismatch", 0);
                    }
                }
                true
            }
            Opcode::FusedMultiplyAdd
            | Opcode::FenvBinary
            | Opcode::FenvCompare
            | Opcode::FenvCompareSignal => {
                let fused = inst.op == Opcode::FusedMultiplyAdd;
                let has_fused = target::is_aarch64(self.program_.target)
                    || target::is_x86_64(self.program_.target);
                if fused && !has_fused {
                    return self.fail(c"fma requires an AArch64 or x86-64 target", 0);
                }
                if !inst.r#type.is_float() || inst.flags != 0 {
                    return self.fail(
                        if fused {
                            c"fma requires scalar floating operands"
                        } else {
                            c"floating environment access requires scalar floating operands"
                        },
                        0,
                    );
                }
                for i in 0..if fused { 3 } else { 2 } {
                    let operand = inst.ops[i];
                    let matching = if operand.is(ValueKind::Float) {
                        operand.float_kind == inst.r#type.kind()
                    } else {
                        self.value_type(operand, &mut r#type) && r#type == inst.r#type
                    };
                    if !matching {
                        return self.fail(
                            if fused {
                                c"fma operand type mismatch"
                            } else {
                                c"floating environment operand type mismatch"
                            },
                            0,
                        );
                    }
                }
                true
            }
            Opcode::Select => {
                if !(inst.r#type.is_integer()
                    || inst.r#type.is_pointer()
                    || inst.r#type.kind() == TypeKind::F32
                    || inst.r#type.kind() == TypeKind::F64)
                    || inst.r#type.kind() == TypeKind::I128
                {
                    return self.fail(c"invalid select type", 0);
                }
                true
            }
            Opcode::Vector => self.check_vector(inst),
            Opcode::Convert | Opcode::FenvConvert => {
                if inst.op == Opcode::FenvConvert
                    && (inst.flags != 0 || !is_floating_conversion(ConvertOp(inst.sub)))
                {
                    return self.fail(c"fenv_convert requires a floating conversion", 0);
                }
                if !is_valid_conversion(ConvertOp(inst.sub), inst.r#type, convert_source_type(inst))
                {
                    return self.fail(c"invalid conversion widths or categories", 0);
                }
                true
            }
            Opcode::VaStart => {
                if self.signature_.unwrap().boundary.arity != CAM_VARIADIC {
                    return self.fail(c"va_start requires a variadic function", 0);
                }
                if !self.value_type(inst.ops[0], &mut r#type) || !r#type.is_pointer() {
                    return self.fail(c"va_start requires a pointer value", 0);
                }
                true
            }
            Opcode::VaArg => {
                if !self.value_type(inst.ops[0], &mut r#type) || !r#type.is_pointer() {
                    return self.fail(c"va_arg requires a pointer value", 0);
                }
                if !is_va_arg_type(inst.r#type) {
                    return self.fail(c"va_arg scalar type is not supported", 0);
                }
                true
            }
            Opcode::ReadMxcsr => {
                inst.r#type.kind() == TypeKind::U32
                    || self.fail(c"read_mxcsr requires a u32 result", 0)
            }
            Opcode::MemorySize | Opcode::MemoryGrow => {
                if !target::is_wasm(self.program_.target) {
                    return self.fail(c"memory page operations require a Wasm target", 0);
                }
                if inst.r#type != self.program_.wasm_page_type() {
                    return self.fail(
                        c"memory page operation result must match the Wasm memory width",
                        0,
                    );
                }
                inst.op == Opcode::MemorySize
                    || inst.ops[0].is(ValueKind::Integer)
                    || (self.value_type(inst.ops[0], &mut r#type) && r#type == inst.r#type)
                    || self.fail(
                        c"memory_grow page count must match the Wasm memory width",
                        0,
                    )
            }
            Opcode::WriteMxcsr => {
                (inst.r#type.kind() == TypeKind::U32
                    && (inst.ops[0].is(ValueKind::Integer)
                        || (self.value_type(inst.ops[0], &mut r#type)
                            && r#type.kind() == TypeKind::U32)))
                    || self.fail(c"write_mxcsr requires a u32 value", 0)
            }
            Opcode::StackSave => {
                inst.r#type.is_pointer() || self.fail(c"stack_save requires a pointer result", 0)
            }
            Opcode::FrameAddress => {
                inst.r#type.is_pointer() || self.fail(c"frame_address requires a pointer result", 0)
            }
            Opcode::StackRestore => {
                (self.value_type(inst.ops[0], &mut r#type) && r#type.is_pointer())
                    || self.fail(c"stack_restore requires a pointer mark", 0)
            }
            Opcode::StackAlloc => {
                if !inst.ops[0].is(ValueKind::Integer)
                    && (!self.value_type(inst.ops[0], &mut r#type) || !r#type.is_integer())
                {
                    return self.fail(c"stack_alloc requires an integer size", 0);
                }
                true
            }
            Opcode::Store | Opcode::Copy => {
                if inst.r#type.is_vector() && !self.vector_value(inst.ops[0]) {
                    return self.fail(c"vector literal must be zero", 0);
                }
                true
            }
            Opcode::Asm => self.check_assembly(inst),
            Opcode::Call => self.check_call(inst),
            Opcode::Return => self.check_return(inst),
            _ => true,
        }
    }
    fn vector_value(&self, value: Value) -> bool {
        if value.is(ValueKind::Integer) {
            return self.body_.unwrap().literals[value.index as usize].low == 0
                && self.body_.unwrap().literals[value.index as usize].high == 0;
        }
        !value.is(ValueKind::Float)
    }
    /// A `v256` is in one register of a processor that has AVX2, and nothing
    /// passes one between functions.
    fn check_wide(&mut self, inst: &Instruction) -> bool {
        let moves = matches!(
            inst.op,
            Opcode::Load | Opcode::Store | Opcode::Copy | Opcode::Phi | Opcode::Vector
        );
        if !moves {
            return self.fail(c"v256 is no operand of this instruction", 0);
        }
        let symbol = &self.program_.symbols[self.function_ as usize];
        if !symbol.metadata.facts.avx2 || !target::is_x86_64(self.program_.target) {
            return self.fail(c"v256 requires a function with avx2 metadata", 0);
        }
        true
    }
    fn check_vector(&mut self, inst: &Instruction) -> bool {
        if inst.sub as u32 >= kVectorOpCount {
            return self.fail(c"unknown vector operation", 0);
        }
        let op = VectorOp(inst.sub);
        let shape = shape_of(op);
        let wide = self.body_.unwrap().wide_vector(inst);
        if inst.r#type != vector_result_type(op, wide) {
            return self.fail(c"vector result type mismatch", 0);
        }
        if shape == VectorShape::Fused && !target::is_x86_64(self.program_.target) {
            return self.fail(c"fused vector operations require an x86-64 target", 0);
        }
        let immediate =
            shape == VectorShape::BinaryImmediate || shape == VectorShape::UnaryImmediate;
        let three = shape == VectorShape::Blend || shape == VectorShape::Fused;
        let needed = if shape == VectorShape::Zero {
            0
        } else if shape == VectorShape::Binary
            || shape == VectorShape::Test
            || shape == VectorShape::BinaryImmediate
            || three
        {
            2
        } else {
            1
        };
        for i in 0..3 {
            let mut r#type = Type::scalar(TypeKind::Void);
            let used = i < needed || (i == 2 && (immediate || three));
            if !used {
                if !inst.ops[i].is(ValueKind::None) {
                    return self.fail(c"too many vector operands", 0);
                }
                continue;
            }
            if i == 2 && immediate {
                if !inst.ops[2].is(ValueKind::Integer)
                    || self.body_.unwrap().literals[inst.ops[2].index as usize].high != 0
                    || self.body_.unwrap().literals[inst.ops[2].index as usize].low > 255
                {
                    return self.fail(c"vector immediate must be a byte", 0);
                }
                continue;
            }
            let operand = inst.ops[i];
            if if shape == VectorShape::FromScalar {
                operand.is(ValueKind::Integer) || operand.is(ValueKind::Float)
            } else {
                operand.is(ValueKind::Integer) && self.vector_value(operand)
            } {
                continue;
            }
            let wanted = Type::scalar(if shape == VectorShape::FromScalar {
                vector_scalar_kind(op)
            } else {
                vector_operand_kind(op, wide)
            });
            if !self.value_type(inst.ops[i], &mut r#type) || r#type != wanted {
                return self.fail(c"vector operand type mismatch", 0);
            }
        }
        true
    }
    fn check_phi(&mut self, inst: &Instruction, block: BlockId) -> bool {
        let body = self.body_.unwrap();
        if (self.block_flags_[block as usize] & kHandlerBlock) != 0 {
            return self.fail(c"phi is not permitted in an exception handler block", 0);
        }
        if !inst.r#type.is_phi_type() {
            return self.fail(c"phi requires a directly representable scalar type", 0);
        }
        if inst.extra_count == 0 || !inst.extra_count.is_multiple_of(2) {
            return self.fail(c"phi requires predecessor/value pairs", 0);
        }
        let predecessors = self.mark_.wrapping_add(1);
        let seen = self.mark_.wrapping_add(2);
        self.mark_ = self.mark_.wrapping_add(2);
        for i in self.pred_first_[block as usize]..self.pred_first_[block.wrapping_add(1) as usize]
        {
            self.marks_[self.preds_[i as usize] as usize] = predecessors;
        }
        let mut i = 0;
        while i < inst.extra_count {
            let pair = body.operands[inst.extra_first as usize + i as usize];
            if !pair.is(ValueKind::Block) || pair.index as usize >= body.blocks.len() {
                return self.fail(c"phi requires predecessor/value pairs", 0);
            }
            let from = pair.index;
            if self.marks_[from as usize] == seen {
                return self.fail(
                    c"duplicate phi predecessor",
                    body.blocks[from as usize].name,
                );
            }
            if self.marks_[from as usize] != predecessors {
                return self.fail(
                    c"phi label is not a predecessor of its block",
                    body.blocks[from as usize].name,
                );
            }
            self.marks_[from as usize] = seen;
            let value = body.operands[inst.extra_first as usize + i as usize + 1];
            match value.kind {
                ValueKind::Temp => {
                    if body.temps[value.index as usize].r#type != inst.r#type {
                        return self.fail(
                            c"phi incoming temporary type mismatch",
                            body.temps[value.index as usize].name,
                        );
                    }
                }
                ValueKind::Integer => {
                    if if inst.r#type.is_vector() {
                        !self.vector_value(value)
                    } else {
                        !inst.r#type.is_integer() && !inst.r#type.is_pointer()
                    } {
                        return self.fail(c"phi integer literal type mismatch", 0);
                    }
                }
                ValueKind::Float => {
                    if value.float_kind != inst.r#type.kind() {
                        return self.fail(c"phi floating literal type mismatch", 0);
                    }
                }
                ValueKind::Symbol => {
                    if !inst.r#type.is_pointer() {
                        return self.fail(c"phi global operand requires ptr type", 0);
                    }
                }
                _ => {
                    return self.fail(c"phi incoming operand is not a scalar value", 0);
                }
            }
            i = i.wrapping_add(2);
        }
        if inst.extra_count / 2
            != self.pred_first_[block.wrapping_add(1) as usize]
                .wrapping_sub(self.pred_first_[block as usize])
        {
            return self.fail(c"phi must name every ordinary predecessor exactly once", 0);
        }
        true
    }
    fn check_call(&mut self, inst: &Instruction) -> bool {
        let callee = inst.ops[0];
        let direct = callee.is(ValueKind::Symbol)
            && is_function_kind(self.program_.symbols[callee.index as usize].kind);
        let Some(signature) = self.program_.call_signature(inst) else {
            return self.fail(
                if direct {
                    c"direct call requires signature"
                } else {
                    c"indirect call requires signature"
                },
                0,
            );
        };
        if (inst.flags & IF_SIGNATURE.0) != 0 {
            // Microsoft's destructors return `this`, which a caller can drop.
            let dropped = target::is_msvc(self.program_.target)
                && inst.r#type.is_void()
                && signature.result.is_pointer();
            if inst.r#type != signature.result && !dropped {
                return self.fail(c"call signature return mismatch", 0);
            }
            if direct {
                let declared = self.program_.functions
                    [self.program_.symbols[callee.index as usize].detail as usize]
                    .signature;
                if declared != kNoId {
                    let boundary = &self.program_.signatures[declared as usize].boundary;
                    if boundary.this_return != signature.boundary.this_return {
                        return self.fail(c"call this_return boundary mismatch", 0);
                    }
                    if boundary.convention != signature.boundary.convention {
                        return self.fail(c"call convention mismatch", 0);
                    }
                }
            }
        } else if !direct {
            return self.fail(c"indirect call requires signature", 0);
        } else {
            if inst.r#type != signature.result {
                return self.fail(c"direct call return mismatch", 0);
            }
        }
        let count = inst.extra_count;
        let parameters = signature.parameter_count;
        let body = self.body_.unwrap();
        let enclosing = self.signature_.unwrap();
        if inst.sub == kTailCall
            && (direct
                || !inst.r#type.is_void()
                || !enclosing.result.is_void()
                || !body.slots.is_empty()
                || signature.boundary.arity != CAM_FIXED
                || signature.boundary.this_return
                || signature.boundary.convention != CCV_DEFAULT
                || enclosing.boundary.convention != CCV_DEFAULT
                || enclosing.boundary.arity != CAM_FIXED
                || enclosing.boundary.this_return
                || parameters != 1
                || enclosing.parameter_count != 1
                || !self.program_.parameters[signature.first_parameter as usize]
                    .r#type
                    .is_pointer()
                || !self.program_.parameters[enclosing.first_parameter as usize]
                    .r#type
                    .is_pointer()
                || self.program_.parameters[signature.first_parameter as usize]
                    .metadata
                    .pass
                    != PPM_DIRECT
                || self.program_.parameters[enclosing.first_parameter as usize]
                    .metadata
                    .pass
                    != PPM_DIRECT
                || inst.next == kNoId
                || body.instructions[inst.next as usize].op != Opcode::Return)
        {
            return self.fail(c"invalid required tail call", 0);
        }
        if if signature.boundary.arity == CAM_FIXED {
            count != parameters
        } else {
            count < parameters
        } {
            return self.fail(c"call arity mismatch", 0);
        }
        for i in 0..parameters {
            let argument = self.body_.unwrap().operands[inst.extra_first.wrapping_add(i) as usize];
            let parameter =
                &self.program_.parameters[signature.first_parameter as usize + i as usize];
            let mut actual = Type::scalar(TypeKind::Void);
            if object_vector_bytes(parameter.metadata.classes) != 0
                && (!self.value_type(argument, &mut actual) || actual != parameter.r#type)
            {
                return self.fail(
                    c"wide vector call argument requires matching object storage",
                    0,
                );
            }
            if parameter.r#type.is_vector() && !self.vector_value(argument) {
                return self.fail(c"vector argument literal must be zero", 0);
            }
            if argument.is(ValueKind::Slot)
                && self.program_.parameters[signature.first_parameter as usize + i as usize]
                    .metadata
                    .pass
                    == PPM_DIRECT
                && self.body_.unwrap().slots[argument.index as usize].r#type
                    != self.program_.parameters[signature.first_parameter as usize + i as usize]
                        .r#type
            {
                return self.fail(
                    c"call argument slot type does not match the parameter type",
                    self.body_.unwrap().slots[argument.index as usize].name,
                );
            }
        }
        if (inst.flags & IF_COPY_ELISION.0) != 0 {
            if !direct {
                return self.fail(c"copy elision requires a direct call", 0);
            }
            if !inst.r#type.is_void() || count < 2 {
                return self.fail(
                    c"copy elision requires a direct void call with destination and source",
                    0,
                );
            }
        }
        true
    }
    fn check_return(&mut self, inst: &Instruction) -> bool {
        let has_value = !inst.ops[0].is(ValueKind::None);
        if inst.r#type != self.signature_.unwrap().result || has_value == inst.r#type.is_void() {
            return self.fail(c"return type does not match function", 0);
        }
        let mut actual = Type::scalar(TypeKind::Void);
        if object_vector_bytes(self.signature_.unwrap().boundary.result_classes) != 0
            && (!self.value_type(inst.ops[0], &mut actual) || actual != inst.r#type)
        {
            return self.fail(c"wide vector return requires matching object storage", 0);
        }
        if inst.r#type.is_vector() && !self.vector_value(inst.ops[0]) {
            return self.fail(c"vector literal must be zero", 0);
        }
        true
    }
}

impl Drop for Validator<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.name_marks_));
        drop(std::mem::take(&mut self.marks_));
        drop(std::mem::take(&mut self.fill_));
        drop(std::mem::take(&mut self.preds_));
        drop(std::mem::take(&mut self.pred_first_));
        drop(std::mem::take(&mut self.edges_));
        drop(std::mem::take(&mut self.block_flags_));
        drop(std::mem::take(&mut self.position_));
    }
}

pub fn validate_program(
    program: &Program,
    diagnostic: &mut Diagnostic,
) -> Result<bool, StringError> {
    let mut validator = Validator::new(program, Threads::ONE);
    let valid = validator.run();
    validator.report(valid, diagnostic)
}
pub fn validate_constructed_program(
    program: &Program,
    diagnostic: &mut Diagnostic,
    spellings: bool,
) -> Result<bool, StringError> {
    validate_constructed_program_on_threads(program, diagnostic, spellings, Threads::ONE)
}
/// [`validate_constructed_program`] on up to `threads` threads, with the same
/// result.
pub fn validate_constructed_program_on_threads(
    program: &Program,
    diagnostic: &mut Diagnostic,
    spellings: bool,
    threads: Threads,
) -> Result<bool, StringError> {
    let bodies = program.functions.iter().filter_map(|f| f.body.get());
    let threads = match threads == Threads::ONE {
        true => threads,
        false => threads.for_load(
            bodies.map(|body| body.instructions.len()).sum(),
            INSTRUCTIONS,
        ),
    };
    let mut validator = Validator::new(program, threads);
    let valid = match validator.check_construction(spellings) {
        Ok(true) => validator.run(),
        Ok(false) => Ok(false),
        Err(error) => Err(error.into()),
    };
    validator.report(valid, diagnostic)
}
pub fn describe(program: &Program, diagnostic: &Diagnostic) -> Result<ByteString, StringError> {
    let mut text = crate::compat::cpp_try!(ByteString::from_bytes(
        diagnostic.message.unwrap().to_bytes(),
    ));
    if diagnostic.detail != 0 {
        let spelling = program.spelling_cstr(diagnostic.detail);
        let mut suffix = crate::compat::cpp_try!(ByteString::from_bytes(b": "));
        crate::compat::cpp_try!(suffix.append(spelling.to_bytes()));
        crate::compat::cpp_try!(text.append(suffix.as_bytes()));
    }
    if diagnostic.function != kNoId {
        let spelling = program.spelling_cstr(program.symbols[diagnostic.function as usize].name);
        let mut suffix = crate::compat::cpp_try!(ByteString::from_bytes(b" in function @"));
        crate::compat::cpp_try!(suffix.append(spelling.to_bytes()));
        crate::compat::cpp_try!(text.append(suffix.as_bytes()));
    }
    Ok(text)
}
pub fn apply_legacy_roles(program: &mut Program) {
    let legacy = [SR_ENTRY, SR_INIT, SR_FINI];
    let mut taken_roles = 0u32;
    for symbol in &program.symbols {
        if symbol.metadata.facts.role <= SR_FINI {
            taken_roles |= 1u32 << symbol.metadata.facts.role.0;
        }
    }
    if (taken_roles & (1u32 << SR_ENTRY.0)) != 0 {
        return;
    }
    for role in legacy {
        let name = legacy_role_symbol(role).unwrap();
        let taken = (taken_roles & (1u32 << role.0)) != 0;
        let found = program.names.find_bytes(name.to_bytes());
        let id = program.find_symbol(found);
        if taken || id == kNoId {
            continue;
        }
        let symbol = &program.symbols[id as usize];
        if (symbol.kind == SymbolKind::FunctionDefinition
            || !find_assembly_function(program, id).is_null())
            && symbol.metadata.facts.role == SR_NONE
            && !symbol.metadata.facts.no_builtin
        {
            program.symbols[id as usize].metadata.facts.role = role;
        }
    }
}
