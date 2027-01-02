use super::lowir_types_h::TypeKind;
use super::mir_facts_cpp::flags_dead_in;
use super::mir_facts_h::{narrow_kind, plain_gpr};
use super::mir_h::*;
use super::native_asm_binding_h::AssemblySites;
use super::type_kinds_h::{narrow_integer, register_bytes};
use crate::compat::{BadAlloc, shared::Shared, vector};

const kEvery: u32 = 0xffff;
fn bit(r: Reg) -> u32 {
    if r < 16 { 1u32 << r } else { 0 }
}
fn address_regs(op: &Operand) -> u32 {
    if op.kind == OperandKind::Mem {
        bit(op.reg) | bit(op.index)
    } else {
        0
    }
}
fn named_regs(inst: &Inst) -> u32 {
    let mut regs = 0;
    for op in &inst.ops[..inst.nops as usize] {
        regs |= if op.kind == OperandKind::Reg {
            bit(op.reg)
        } else {
            address_regs(op)
        };
    }
    regs
}
fn alu_bytes(inst: &Inst) -> u32 {
    if inst.r#type == TypeKind::Void || inst.r#type == TypeKind::Ptr {
        8
    } else {
        register_bytes(inst.r#type)
    }
}
struct Halves<'a> {
    f: &'a mut Function,
    r#in: Vec<u32>,
    narrowed: u32,
}
impl<'a> Halves<'a> {
    fn new(function: &'a mut Function) -> Result<Self, BadAlloc> {
        let mut r#in = Vec::new();
        vector::resize(&mut r#in, function.blocks.len(), 0)?;
        Ok(Self {
            f: function,
            r#in,
            narrowed: 0,
        })
    }
}

#[inline(always)]
fn entry(inputs: &[u32], block: u32) -> u32 {
    if (block as usize) < inputs.len() {
        inputs[block as usize]
    } else {
        kEvery
    }
}

struct HalfStep<'a> {
    assembly: Option<&'a AssemblySites>,
    landings: &'a [EhLanding],
    jump_targets: &'a [u32],
    inputs: &'a [u32],
    narrowed: &'a mut u32,
}

impl HalfStep<'_> {
    // The entry contract guarantees initialized opcodes for every private demand.
    fn two_address(&mut self, inst: &mut Inst, suffix: &[Inst], wanted: u32, rewrite: bool) -> u32 {
        let dst = inst.ops[0];
        let op = inst.opcode();
        let unary = op == Op::Neg || op == Op::Not;
        let w = if unary {
            if narrow_kind(inst.r#type) { 4 } else { 8 }
        } else {
            alu_bytes(inst)
        };
        let reads_dst = !(op == Op::Imul && inst.nops == 3);
        let mut sources = 0;
        let mut addresses = 0;
        for op in inst.ops.iter().take(inst.nops as usize).skip(1) {
            sources |= if op.kind == OperandKind::Reg {
                bit(op.reg)
            } else {
                0
            };
            addresses |= address_regs(op);
        }
        if dst.kind != OperandKind::Reg {
            return wanted | address_regs(&dst) | addresses | if w == 8 { sources } else { 0 };
        }
        if dst.reg >= 16 {
            return kEvery;
        }
        let d = bit(dst.reg);
        if w < 4 {
            return wanted | addresses;
        }
        if w == 4 {
            return (wanted & !d) | addresses;
        }
        if op == Op::And
            && inst.ops[1].is_imm()
            && inst.ops[1].imm >= 0
            && inst.ops[1].imm <= 0xffffffff
        {
            return wanted & !d;
        }
        let carries = op == Op::Adc || op == Op::Sbb;
        if wanted & d != 0 || carries || (op != Op::Not && { !flags_dead_in(suffix) }) {
            return wanted | if reads_dst { d } else { 0 } | sources | addresses;
        }
        if rewrite && !(op == Op::Imul && (inst.nops == 3 || inst.ops[1].is_imm())) {
            inst.r#type = TypeKind::U32;
            if inst.nops == 2 && inst.ops[1].is_imm() {
                inst.ops[1].imm = inst.ops[1].imm as i32 as i64;
            }
            *self.narrowed = self.narrowed.wrapping_add(1);
        }
        (wanted & !d) | addresses
    }
    fn shift(&mut self, inst: &mut Inst, suffix: &[Inst], wanted: u32, rewrite: bool) -> u32 {
        let dst = inst.ops[0];
        let w = if inst.r#type == TypeKind::U32 { 4 } else { 8 };
        if dst.kind != OperandKind::Reg {
            return wanted | address_regs(&dst);
        }
        if dst.reg >= 16 {
            return kEvery;
        }
        let d = bit(dst.reg);
        let constant = inst.ops[1].is_imm();
        let count = if constant {
            (inst.ops[1].imm & (w * 8 - 1)) as u32
        } else {
            0
        };
        if constant && count == 0 {
            return wanted;
        }
        if w == 4 {
            return wanted & !d;
        }
        if inst.opcode() == Op::Shl
            && constant
            && count < 32
            && wanted & d == 0
            && flags_dead_in(suffix)
        {
            if rewrite {
                inst.r#type = TypeKind::U32;
                *self.narrowed = self.narrowed.wrapping_add(1);
            }
            return wanted;
        }
        wanted | d
    }
    /// The upper halves that the landing of `inst` reads.
    fn landing(&self, inst: &Inst) -> u32 {
        if inst.eh == 0 {
            return 0;
        }
        let Some(landing) = self.landings.get(inst.eh as usize - 1) else {
            return kEvery;
        };
        [landing.pad, landing.select]
            .into_iter()
            .filter(|&block| block != super::lowir_instruction_h::kNoId)
            .fold(0, |wanted, block| wanted | entry(self.inputs, block))
    }
    fn call(&self, inst: &Inst, mut wanted: u32) -> u32 {
        if inst.opcode() == Op::TailJump {
            wanted = 0;
        }
        wanted |= self.landing(inst);
        (wanted & !call_clobbers(inst))
            | ((inst.aux & kEvery) & !narrow_arguments(inst))
            | named_regs(inst)
    }
    /// An assembly block reads the whole registers of its operands and
    /// addresses, except of operands whose types leave the upper half open.
    fn assembly(&self, inst: &Inst, wanted: u32) -> u32 {
        let plans = self.assembly.map_or(&[][..], |sites| &sites.plans);
        let plan = plans.get(inst.ops[0].imm as usize).and_then(Shared::get);
        let reads = inst.aux & kEvery & !plan.map_or(0, |plan| plan.reads_low);
        (wanted & !inst.aux2) | reads | named_regs(inst) | self.landing(inst)
    }
    fn before(
        &mut self,
        current: &mut Inst,
        suffix: &[Inst],
        mut wanted: u32,
        rewrite: bool,
    ) -> u32 {
        // Every arm reads the operands before it rewrites the instruction.
        let inst = &*current;
        let (a, b) = (&inst.ops[0], &inst.ops[1]);
        for op in &inst.ops[..inst.nops as usize] {
            if op.kind == OperandKind::Label {
                wanted |= entry(self.inputs, op.symbol);
            }
        }
        let to_gpr = inst.nops >= 1 && plain_gpr(a);
        let d = if to_gpr { bit(a.reg) } else { 0 };
        let op = inst.opcode();
        match op {
            Op::Nop | Op::Jcc | Op::Jmp | Op::Setcc | Op::Prologue => wanted,
            Op::Mov => {
                if !to_gpr || inst.nops != 2 {
                    return kEvery;
                }
                if b.kind == OperandKind::Reg {
                    if b.reg >= 16 {
                        return kEvery;
                    }
                    if wanted & d != 0 {
                        return (wanted & !d) | bit(b.reg);
                    }
                    if rewrite && b.reg != a.reg {
                        current.op = Op::Zext;
                        current.r#type = TypeKind::U32;
                        *self.narrowed = self.narrowed.wrapping_add(1);
                    }
                    return wanted;
                }
                if rewrite && b.is_imm() && wanted & d == 0 && (b.imm < 0 || b.imm > 0xffffffff) {
                    let low = b.imm as u32 as i64;
                    current.ops[1].imm = low;
                    *self.narrowed = self.narrowed.wrapping_add(1);
                }
                wanted & !d
            }
            Op::Load => {
                if !to_gpr {
                    return kEvery;
                }
                let base = address_regs(b);
                if rewrite
                    && wanted & d == 0
                    && (inst.r#type == TypeKind::I32
                        || (inst.flags & MF_VOLATILE.0 == 0
                            && (inst.r#type == TypeKind::I64 || inst.r#type == TypeKind::Ptr)))
                {
                    current.r#type = TypeKind::U32;
                    *self.narrowed = self.narrowed.wrapping_add(1);
                }
                (wanted & !d) | base
            }
            Op::Store => {
                wanted
                    | address_regs(a)
                    | if b.kind == OperandKind::Reg && register_bytes(inst.r#type) == 8 {
                        bit(b.reg)
                    } else {
                        0
                    }
            }
            Op::Lea => {
                if !to_gpr {
                    return kEvery;
                }
                if inst.r#type == TypeKind::I32 {
                    return wanted & !d;
                }
                if wanted & d != 0
                    || b.kind != OperandKind::Mem
                    || b.symbol != super::lowir_instruction_h::kNoId
                    || b.reg >= 16
                    || (b.index != kNoReg && b.index >= 16)
                {
                    return (wanted & !d) | address_regs(b);
                }
                if rewrite {
                    current.r#type = TypeKind::I32;
                    *self.narrowed = self.narrowed.wrapping_add(1);
                }
                wanted
            }
            Op::Add
            | Op::Sub
            | Op::And
            | Op::Or
            | Op::Xor
            | Op::Adc
            | Op::Sbb
            | Op::Imul
            | Op::Neg
            | Op::Not => self.two_address(current, suffix, wanted, rewrite),
            Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror => {
                self.shift(current, suffix, wanted, rewrite)
            }
            Op::Cmp | Op::Test | Op::Bt => {
                if register_bytes(inst.r#type) != 8
                    || (op == Op::Test && b.is_imm() && b.imm >= 0 && b.imm <= 0x7fffffff)
                {
                    return wanted | address_regs(a) | address_regs(b);
                }
                wanted | named_regs(inst)
            }
            Op::Cmov => {
                if !to_gpr {
                    return kEvery;
                }
                wanted
                    | address_regs(b)
                    | if wanted & d != 0 && b.kind == OperandKind::Reg {
                        bit(b.reg)
                    } else {
                        0
                    }
            }
            Op::Movzx => {
                if to_gpr {
                    wanted & !d
                } else {
                    kEvery
                }
            }
            Op::Sext | Op::Zext => {
                if !to_gpr || register_bytes(inst.r#type) == 8 {
                    return kEvery;
                }
                let word = if op == Op::Sext {
                    TypeKind::I32
                } else {
                    TypeKind::U32
                };
                if rewrite && wanted & d == 0 && inst.r#type == word {
                    if inst.nops == 2 && b.reg != a.reg {
                        *self.narrowed =
                            self.narrowed
                                .wrapping_add(if op == Op::Sext { 1 } else { 0 });
                        current.op = Op::Zext;
                        current.r#type = TypeKind::U32;
                    } else {
                        current.op = Op::Nop;
                        current.nops = 0;
                        *self.narrowed = self.narrowed.wrapping_add(1);
                    }
                }
                wanted & !d
            }
            Op::Cqo => {
                if inst.r#type == TypeKind::I32 {
                    wanted & !bit(RDX)
                } else {
                    (wanted & !bit(RDX)) | bit(RAX)
                }
            }
            Op::Idiv | Op::Div => {
                if inst.r#type == TypeKind::I32 {
                    return (wanted & !(bit(RAX) | bit(RDX))) | address_regs(a);
                }
                wanted | bit(RAX) | bit(RDX) | named_regs(inst)
            }
            Op::MulWide | Op::ImulWide => (wanted & !bit(RDX)) | bit(RAX) | named_regs(inst),
            Op::Call | Op::TailJump => self.call(inst, wanted),
            Op::Asm => self.assembly(inst, wanted),
            Op::Ret => {
                if inst.nops == 0 {
                    return bit(RAX) | bit(RDX);
                }
                if a.kind == OperandKind::Reg && !narrow_integer(inst.r#type) {
                    bit(a.reg)
                } else {
                    0
                }
            }
            Op::JumpTable | Op::IndirectJump => {
                wanted = named_regs(inst);
                let mut k = inst.aux;
                while k < inst.aux.wrapping_add(inst.aux2) && (k as usize) < self.jump_targets.len()
                {
                    wanted |= entry(self.inputs, self.jump_targets[k as usize]);
                    k = k.wrapping_add(1);
                }
                wanted
            }
            Op::CopyBytes | Op::ZeroBytes => {
                if inst.flags & MF_COPY_DYNAMIC.0 != 0 {
                    kEvery
                } else {
                    wanted | named_regs(inst)
                }
            }
            Op::FMov
            | Op::FAdd
            | Op::FSub
            | Op::FMul
            | Op::FDiv
            | Op::FNeg
            | Op::FAbs
            | Op::FCmp
            | Op::Vector => wanted | named_regs(inst),
            _ => kEvery,
        }
    }
}

impl Halves<'_> {
    fn sweep(&mut self, rewrite: bool) -> bool {
        let held = bit(RSP)
            | if self.f.omit_frame_pointer {
                0
            } else {
                bit(RBP)
            }
            | reserved_gprs(self.f);
        let mut grew = false;
        let count = self.f.blocks.len() as u32 as usize;
        for (b, block) in self.f.blocks[..count].iter().enumerate().rev() {
            let end = block.first.wrapping_add(block.count);
            let run = &mut self.f.insts[block.first as usize..end as usize];
            // The failed postfix decrement was on a discarded local. The
            // tail search still demands opcodes right to left until non-Nop.
            let last = run
                .iter()
                .rev()
                .map(Inst::opcode)
                .find(|&op| op != Op::Nop)
                .unwrap_or(Op::Nop);
            let leaves = last == Op::Jmp
                || last == Op::Ret
                || last == Op::TailJump
                || last == Op::JumpTable
                || last == Op::IndirectJump
                || last == Op::Trap
                || last == Op::Resume
                || last == Op::Throw;
            let mut wanted = if leaves {
                0
            } else {
                entry(&self.r#in, (b as u32).wrapping_add(1))
            };
            let mut demand = HalfStep {
                assembly: self.f.assembly.get(),
                landings: &self.f.eh.landings,
                jump_targets: &self.f.jump_targets,
                inputs: &self.r#in,
                narrowed: &mut self.narrowed,
            };
            for i in (0..run.len()).rev() {
                let (_, tail) = run.split_at_mut(i);
                let (current, suffix) = tail.split_first_mut().unwrap();
                wanted = demand.before(current, suffix, wanted | held, rewrite) | held;
            }
            if wanted & !self.r#in.get(b).copied().unwrap_or(kEvery) != 0 {
                self.r#in[b] |= wanted;
                grew = true;
            }
        }
        grew
    }
}
pub fn narrow_unread_halves(function: &mut Function) -> Result<u32, BadAlloc> {
    if function.eh_records_pushed || function.blocks.is_empty() {
        return Ok(0);
    }
    // A sweep goes from the last block to the first. What it finds has to go
    // round again only where a block leads back to itself or to one before it.
    let (mut leads, mut back) = (function.blocks.len() > 1, false);
    for (b, block) in function.blocks.iter().enumerate() {
        let ahead = |target: u32| target as usize > b;
        let end = block.first.wrapping_add(block.count);
        for inst in &function.insts[block.first as usize..end as usize] {
            let op = inst.opcode();
            if op == Op::EhPush || op == Op::WideCmpBranch {
                return Ok(0);
            }
            for arg in &inst.ops[..inst.nops as usize] {
                if arg.kind == OperandKind::Label {
                    leads = true;
                    back |= !ahead(arg.symbol);
                }
            }
            if inst.eh != 0 {
                leads = true;
                back |= (function.eh.landings.get(inst.eh as usize - 1))
                    .is_none_or(|landing| !ahead(landing.pad) || !ahead(landing.select));
            }
            if op == Op::JumpTable || op == Op::IndirectJump {
                leads = true;
                let targets = inst.aux as usize..inst.aux.wrapping_add(inst.aux2) as usize;
                back |= (function.jump_targets.get(targets))
                    .is_none_or(|targets| !targets.iter().all(|&target| ahead(target)));
            }
        }
    }
    let mut halves = if !leads {
        Halves {
            f: function,
            r#in: Vec::new(),
            narrowed: 0,
        }
    } else {
        Halves::new(function)?
    };
    while back && halves.sweep(false) {}
    halves.sweep(true);
    Ok(halves.narrowed)
}
