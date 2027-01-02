use super::native_asm_binding_h::AssemblySites;
use crate::compat::byte_string::StaticCStr;
use crate::compat::shared::Shared;
pub use crate::eh_tables_h::*;
use crate::lowir_instruction_h::{DebugLocation, SlotId, SymbolId, kNoId};
use crate::lowir_name_table_h::NameId;
use crate::lowir_types_h::{Type, TypeKind};
pub use crate::operand_h::*;

// A default-initialized C++ Inst leaves op uninitialized and every producer
// writes it before the first read; Inst() zero-initializes it. Inst::default()
// is the value-initialized form, op zero, so the opcode is always readable.
// Producers that write op at once leave a dead zero store, which the
// optimizer removes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Inst {
    pub op: Op,
    pub r#type: TypeKind,
    pub type2: TypeKind,
    pub sub: u8,
    pub flags: u16,
    pub nops: u8,
    /// Of a call by Windows' convention, the argument registers of which the
    /// callee reads one byte, packed by [`pack_narrow_arguments`]. Otherwise the
    /// vector registers that the emitter takes for this instruction, where they
    /// aren't the function's: the second and, in the low half, the first, each
    /// counted from `xmm0` and one more.
    pub detail: u8,
    pub aux: u32,
    pub aux2: u32,
    pub location: u32,
    pub eh: u32,
    pub ops: [Operand; 3],
}
/// The `aux` of a fused multiply-add ([`Op::Vector`]) whose destination is
/// the addend, not the first factor.
pub const kFusedAccumulates: u32 = 1;
/// The bytes of the smallest page of memory.
pub const kPageBytes: u32 = 4096;
/// More pages of a frame than this are touched in a loop ([`Function::probed`]).
pub const kProbedInLine: u32 = 4;
impl Inst {
    /// The opcode, read by value as the C++ reads the member.
    #[inline(always)]
    pub fn opcode(&self) -> Op {
        self.op
    }
}
impl Default for Inst {
    fn default() -> Self {
        Self {
            op: Op(0),
            r#type: TypeKind::Void,
            type2: TypeKind::Void,
            sub: 0,
            flags: 0,
            nops: 0,
            detail: 0,
            aux: 0,
            aux2: 0,
            location: 0,
            eh: 0,
            ops: [Operand::default(); 3],
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbiPart {
    pub reg: Reg,
    pub stack: i32,
    pub r#type: TypeKind,
}
impl Default for AbiPart {
    fn default() -> Self {
        Self {
            reg: kNoReg,
            stack: 0,
            r#type: TypeKind::I64,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbiParam {
    pub name: NameId,
    pub r#type: Type,
    pub first_part: u32,
    pub part_count: u32,
}
impl Default for AbiParam {
    fn default() -> Self {
        Self {
            name: 0,
            r#type: Type(0),
            first_part: 0,
            part_count: 0,
        }
    }
}
// Records without member initializers are constructed by their producers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameBinding {
    pub kind: BindingKind,
    pub name: NameId,
    pub label: Option<StaticCStr>,
    pub offset: i32,
    pub r#type: Type,
}
// MIR run invariant. A block's instructions are insts[first..first + count]
// of its function. The emitter sets first to insts.len() when it opens a block
// and count when it closes it, and a pass that moves instructions rewrites
// both together, so every run lies inside insts; the source walks the runs
// with operator[] on that. An unchecked access whose SAFETY comment says
// "MIR run" relies on it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub name: NameId,
    pub edge_from: u32,
    pub edge_to: u32,
    pub first: u32,
    pub count: u32,
    pub landing: bool,
    pub fallen_into: bool,
    pub r#loop: bool,
    pub counted: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSlot {
    pub slot: SlotId,
    pub offset: i32,
}

pub struct Function {
    pub symbol: SymbolId,
    pub params: Vec<AbiParam>,
    pub parts: Vec<AbiPart>,
    pub return_type: Type,
    pub return_parts: [AbiPart; 2],
    pub return_part_count: u8,
    pub word_bytes: u8,
    pub stack_size: u32,
    pub scratch_bytes: u32,
    pub scratch_offset: i32,
    /// A caller of Windows' convention relies on `rdi`, `rsi` and `xmm6` to
    /// `xmm15`.
    pub windows_caller: bool,
    /// Those of its vector registers that the function saves, by number.
    pub saved_vectors: u32,
    /// Where it keeps them, the lowest register first, if there are any.
    pub vector_saves: i32,
    /// The two vector registers that instructions may change without naming
    /// them: `xmm14` and `xmm15`, or others that a caller needs no more.
    pub scratch_vectors: [Reg; 2],
    /// Some call is not by Windows' convention: its callee may change `rdi`,
    /// `rsi` and `xmm6` to `xmm15`.
    pub calls_other_convention: bool,
    /// The stack pointer moves in the body, so `rbp` holds the fixed part of
    /// the frame, as Microsoft's unwinder reads it.
    pub frame_register: bool,
    pub preserve_mask: u32,
    pub preserve_offset: i32,
    pub bindings: Vec<FrameBinding>,
    pub debug_slots: Vec<DebugSlot>,
    /// Whether those stay apart from all other storage.
    pub keeps_variables: bool,
    pub blocks: Vec<Block>,
    pub insts: Vec<Inst>,
    pub assembly: Shared<AssemblySites>,
    pub locations: Vec<DebugLocation>,
    pub jump_targets: Vec<u32>,
    pub code_labels: Vec<crate::lowir_program_h::CodeLabel>,
    pub variadic: bool,
    pub eh_records_pushed: bool,
    pub branches_laid_out: bool,
    pub placement_valid: bool,
    pub duplicate_epilogues: bool,
    pub wide_bulk: bool,
    pub align_loops: bool,
    pub o3_layout: bool,
    pub cold: bool,
    pub omit_frame_pointer: bool,
    pub shrink_wrapped: bool,
    /// The function touches every page of its frame in turn while it takes
    /// them. A thread's stack ends in a page that cannot be touched, and a
    /// larger frame would reach what is below it.
    pub probed: bool,
    /// Values and objects that are not needed at the same time share bytes.
    pub shared_frame: bool,
    /// Vector instructions have their VEX forms.
    pub vex: bool,
    /// Some of them work on 32 bytes.
    pub wide_vectors: bool,
    pub aligned_base: u32,
    pub aligned_disp: i32,
    pub aligned_bytes: u32,
    pub cold_split_block: u32,
    pub eh: EhTables,
}
// One thread selects a function and another encodes it.
const _: () = {
    const fn sent<T: Send>() {}
    sent::<Function>();
};
impl Default for Function {
    fn default() -> Self {
        Self {
            symbol: kNoId,
            params: Vec::new(),
            parts: Vec::new(),
            return_type: Type(0),
            return_parts: [AbiPart::default(); 2],
            return_part_count: 0,
            word_bytes: 8,
            stack_size: 0,
            scratch_bytes: 0,
            scratch_offset: 0,
            windows_caller: false,
            saved_vectors: 0,
            vector_saves: 0,
            scratch_vectors: [XMM14, XMM15],
            calls_other_convention: false,
            frame_register: false,
            preserve_mask: 0,
            preserve_offset: 0,
            bindings: Vec::new(),
            debug_slots: Vec::new(),
            keeps_variables: false,
            blocks: Vec::new(),
            insts: Vec::new(),
            assembly: Shared::default(),
            locations: Vec::new(),
            jump_targets: Vec::new(),
            code_labels: Vec::new(),
            variadic: false,
            eh_records_pushed: false,
            branches_laid_out: false,
            placement_valid: false,
            duplicate_epilogues: false,
            wide_bulk: false,
            align_loops: false,
            o3_layout: false,
            cold: false,
            omit_frame_pointer: false,
            shrink_wrapped: false,
            probed: false,
            shared_frame: false,
            vex: false,
            wide_vectors: false,
            aligned_base: 0,
            aligned_disp: 0,
            aligned_bytes: 0,
            cold_split_block: kNoId,
            eh: EhTables::default(),
        }
    }
}
impl Function {
    /// Whether the epilogue gives the caller registers of its own back, which
    /// the passes that form frameless paths and rename registers do not allow
    /// for: a function that a caller of Windows' convention calls.
    pub fn restores_caller_registers(&self) -> bool {
        self.preserve_mask & crate::registers_h::kCallerSavedGprs != 0 || self.windows_caller
    }

    pub fn clear(&mut self) {
        self.symbol = kNoId;
        self.params.clear();
        self.parts.clear();
        self.return_part_count = 0;
        self.word_bytes = 8;
        self.scratch_bytes = 0;
        self.stack_size = self.scratch_bytes;
        self.scratch_offset = 0;
        self.windows_caller = false;
        self.saved_vectors = 0;
        self.vector_saves = 0;
        self.scratch_vectors = [XMM14, XMM15];
        self.calls_other_convention = false;
        self.frame_register = false;
        self.preserve_mask = 0;
        self.preserve_offset = 0;
        self.bindings.clear();
        self.debug_slots.clear();
        self.keeps_variables = false;
        self.blocks.clear();
        self.insts.clear();
        self.assembly.reset();
        self.locations.clear();
        self.jump_targets.clear();
        self.code_labels.clear();
        self.variadic = false;
        self.eh_records_pushed = false;
        self.branches_laid_out = false;
        self.placement_valid = false;
        self.duplicate_epilogues = false;
        self.wide_bulk = false;
        self.align_loops = false;
        self.o3_layout = false;
        self.cold = false;
        self.omit_frame_pointer = false;
        self.shrink_wrapped = false;
        self.probed = false;
        self.vex = false;
        self.wide_vectors = false;
        self.aligned_bytes = 0;
        self.aligned_base = self.aligned_bytes;
        self.aligned_disp = 0;
        self.cold_split_block = kNoId;
        self.eh.clear();
    }
}
impl Drop for Function {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.eh));
        drop(std::mem::take(&mut self.code_labels));
        drop(std::mem::take(&mut self.jump_targets));
        drop(std::mem::take(&mut self.locations));
        self.assembly.reset();
        drop(std::mem::take(&mut self.insts));
        drop(std::mem::take(&mut self.blocks));
        drop(std::mem::take(&mut self.debug_slots));
        drop(std::mem::take(&mut self.bindings));
        drop(std::mem::take(&mut self.parts));
        drop(std::mem::take(&mut self.params));
    }
}
pub fn reserved_gprs(function: &Function) -> u32 {
    if function.aligned_base != 0 {
        1u32 << R12
    } else {
        0
    }
}
pub fn in_aligned_region(function: &Function, disp: i32) -> bool {
    function.aligned_base != 0
        && disp >= function.aligned_disp
        && disp <= function.aligned_disp + function.aligned_bytes as i32
}
#[repr(C)]
pub struct Startup {
    // Rust drops fields in declaration order. The C++ shutdown list drops first.
    pub destructors: Vec<SymbolId>,
    pub constructors: Vec<SymbolId>,
    pub init: SymbolId,
    pub entry: SymbolId,
    pub fini: SymbolId,
    pub atexit: SymbolId,
    pub entry_params: u32,
}
impl Default for Startup {
    fn default() -> Self {
        Self {
            constructors: Vec::new(),
            destructors: Vec::new(),
            init: kNoId,
            entry: kNoId,
            fini: kNoId,
            atexit: kNoId,
            entry_params: 0,
        }
    }
}

pub fn pack_narrow_arguments(gprs: u32) -> u8 {
    let mut bits = if gprs & (1u32 << RAX) != 0 { 0x40 } else { 0 };
    for (k, arg_register) in kArgGprs.iter().enumerate() {
        if gprs & (1u32 << *arg_register) != 0 {
            bits |= 1u8 << k;
        }
    }
    bits
}
/// The general registers that a call leaves with other values.
pub fn call_clobbers(call: &Inst) -> u32 {
    use crate::registers_h::{kCallerSavedGprs, kWin64KeptGprs};
    match call.flags & crate::mir_model_h::MF_WIN64.0 {
        0 => kCallerSavedGprs,
        _ => kCallerSavedGprs & !kWin64KeptGprs,
    }
}
pub fn narrow_arguments(call: &Inst) -> u32 {
    unpack_arguments(call.sub)
}
/// The argument registers of `call` of which its callee reads one byte.
pub fn byte_arguments(call: &Inst) -> u32 {
    unpack_arguments(call.detail)
}
fn unpack_arguments(packed: u8) -> u32 {
    let mut gprs = if packed & 0x40 != 0 { 1u32 << RAX } else { 0 };
    for (k, arg_register) in kArgGprs.iter().enumerate() {
        if packed & (1u8 << k) != 0 {
            gprs |= 1u32 << *arg_register;
        }
    }
    gprs
}
