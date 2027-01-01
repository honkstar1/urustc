//! The calls by which the front end tells what a frame has for Microsoft's C++
//! runtime.
//!
//! `__urc_eh_here()` is a call to a routine that returns. The others are no
//! code at all: `cxx_slots` keeps the slots that they name.
use super::function_selector_h::Selecting;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_types_h::{Opcode, ValueKind};
use super::mir_h::{CxxHandler, CxxState};
use super::target_model_h::is_msvc;

impl<'q> Selecting<'q> {
    /// Notes what `inst` tells, if it is one of these calls. True if it has no
    /// code.
    pub(super) fn emit_cxx_eh_call(&mut self, inst: &Instruction) -> bool {
        let program = self.program();
        if !is_msvc(program.target) {
            return false;
        }
        let name = (&program.symbols)[inst.ops[0].index as usize].name;
        let spelled = program.spelling_bytes(name);
        let frame = spelled == b"__urc_eh_frame";
        let tries = spelled.starts_with(b"__urc_eh_tries.");
        if !frame && !tries && !spelled.starts_with(b"__urc_eh_states.") {
            return false;
        }
        let body = self.body();
        let first = inst.extra_first as usize;
        let operands = &body.operands[first..first + inst.extra_count as usize];
        let integer = |at: usize| body.literals[operands[at].index as usize].low;
        if frame {
            // `env` and the noted state come before the caught objects.
            let slots = [0, 1].map(|at| self.slot_home(operands[at]));
            let out = &mut self.out().eh;
            out.cxx_slots.splice(0..0, slots);
            return true;
        }
        self.out().eh.cxx = true;
        if tries {
            for at in (0..operands.len()).step_by(6) {
                let mut place = -1;
                if operands[at + 4].kind == ValueKind::Temp {
                    let offset = self.slot_home(operands[at + 4]);
                    let slots = &mut self.out().eh.cxx_slots;
                    // The frame call, which precedes, has put two there.
                    place = slots.len() as i32;
                    slots.push(offset);
                }
                let r#type = operands[at + 3];
                let handler = CxxHandler {
                    low: integer(at) as i32,
                    high: integer(at + 1) as i32,
                    adjectives: integer(at + 2) as u32,
                    r#type: match r#type.kind {
                        ValueKind::Symbol => r#type.index,
                        _ => kNoId,
                    },
                    slot: place,
                    function: operands[at + 5].index,
                };
                self.out().eh.cxx_handlers.push(handler);
            }
            return true;
        }
        for at in (0..operands.len()).step_by(4) {
            let action = operands[at + 2];
            // `env` is the first.
            let mut slot = 0;
            if operands[at + 3].kind == ValueKind::Temp {
                let offset = self.slot_home(operands[at + 3]);
                let slots = &mut self.out().eh.cxx_slots;
                slot = slots
                    .iter()
                    .position(|&known| known == offset)
                    .unwrap_or(slots.len());
                if slot == slots.len() {
                    slots.push(offset);
                }
            }
            let state = CxxState {
                mark: operands[at].index,
                next: integer(at + 1) as i32,
                action: match action.kind {
                    ValueKind::Symbol => action.index,
                    _ => kNoId,
                },
                slot: slot as u32,
            };
            self.out().eh.cxx_states.push(state);
        }
        true
    }

    /// Where in the frame the slot lies whose address `value` is.
    fn slot_home(&self, value: Value) -> i32 {
        let body = self.body();
        let mut value = self.resolve(value);
        while value.kind == ValueKind::Temp {
            let made = body
                .instructions
                .iter()
                .find(|inst| inst.result == value.index)
                .filter(|inst| matches!(inst.op, Opcode::Addr | Opcode::Copy))
                .expect("an exception table names a slot by its address");
            value = self.resolve(made.ops[0]);
        }
        assert!(
            value.kind == ValueKind::Slot,
            "an exception table names a slot"
        );
        self.state_.slot_offset_[value.index as usize]
    }
}
