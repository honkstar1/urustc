//! The tables by which 64-bit Windows takes down a function's frame.
use super::emitter_h::UnwindFacts;
use crate::compat::{BadAlloc, vector};

const PUSH_NONVOL: u8 = 0;
const ALLOC_LARGE: u8 = 1;
const ALLOC_SMALL: u8 = 2;
const SET_FPREG: u8 = 3;
/// `rbp`, the register of a frame whose size varies.
const FRAME_REGISTER: u8 = 5;
const SAVE_XMM128: u8 = 8;
const SAVE_XMM128_FAR: u8 = 9;

/// What [`encode_unwind_info`] says of a function that leaves the stack
/// pointer and the registers of its caller alone, and so calls nothing.
pub const NOTHING_MOVES: [u8; 4] = [1, 0, 0, 0];

/// Appends what the prologue of `facts` does, its last step first, as the
/// system's `UNWIND_INFO`. With `handler` the place of the personality
/// function follows, and after that belongs its data.
pub fn encode_unwind_info(
    facts: &UnwindFacts,
    handler: bool,
    out: &mut Vec<u8>,
) -> Result<(), BadAlloc> {
    let mut codes: Vec<[u8; 2]> = Vec::new();
    let mut code = |at: u32, operation: u8, info: u8, operands: &[u16]| -> Result<(), BadAlloc> {
        vector::push(&mut codes, [at as u8, info << 4 | operation])?;
        for operand in operands {
            vector::push(&mut codes, operand.to_le_bytes())?;
        }
        Ok(())
    };
    for save in facts.vectors.iter().rev() {
        let (offset, reg) = (save.offset as u32, save.reg - 16);
        match u16::try_from(offset / 16) {
            Ok(scaled) => code(save.end, SAVE_XMM128, reg, &[scaled])?,
            Err(_) => code(save.end, SAVE_XMM128_FAR, reg, &halves(offset))?,
        }
    }
    // The frame register holds the stack pointer of the whole fixed frame,
    // so its offset is zero.
    let framed = facts.frame_register_end;
    if framed != 0 {
        code(framed, SET_FPREG, 0, &[])?;
    }
    let (reserve, at) = (facts.reserve, facts.reserve_end);
    match reserve {
        0 => {}
        1..=128 => code(at, ALLOC_SMALL, (reserve / 8 - 1) as u8, &[])?,
        _ => match u16::try_from(reserve / 8) {
            Ok(scaled) => code(at, ALLOC_LARGE, 0, &[scaled])?,
            Err(_) => code(at, ALLOC_LARGE, 1, &halves(reserve))?,
        },
    }
    for save in facts.saves.iter().rev() {
        code(save.end, PUSH_NONVOL, save.reg, &[])?;
    }
    let ends = [&facts.vectors, &facts.saves].map(|saves| saves.last().map_or(0, |save| save.end));
    let prologue = if reserve == 0 { ends[1] } else { at }
        .max(framed)
        .max(ends[0]);
    const VERSION: u8 = 1;
    const HANDLES_EXCEPTIONS_AND_UNWINDS: u8 = 3 << 3;
    let flags = if handler {
        HANDLES_EXCEPTIONS_AND_UNWINDS
    } else {
        0
    };
    vector::insert_copy(
        out,
        &[
            VERSION | flags,
            prologue as u8,
            codes.len() as u8,
            if framed != 0 { FRAME_REGISTER } else { 0 },
        ],
    )?;
    vector::insert_copy(out, codes.as_flattened())?;
    if codes.len() % 2 == 1 {
        vector::insert_copy(out, &[0; 2])?;
    }
    if handler {
        vector::insert_copy(out, &[0; 4])?;
    }
    Ok(())
}

fn halves(value: u32) -> [u16; 2] {
    [value as u16, (value >> 16) as u16]
}

#[cfg(test)]
mod tests {
    use super::{UnwindFacts, encode_unwind_info};
    use crate::emitter_h::unwind_facts::Save;

    fn encoded(facts: UnwindFacts, handler: bool) -> Vec<u8> {
        let mut out = Vec::new();
        encode_unwind_info(&facts, handler, &mut out).unwrap();
        out
    }

    #[test]
    fn a_function_without_a_frame_has_no_codes() {
        assert_eq!(encoded(UnwindFacts::default(), false), [1, 0, 0, 0]);
    }

    #[test]
    fn the_last_step_of_the_prologue_comes_first() {
        // push rbx (3); sub rsp, 48; movups [rsp + 32], xmm6
        let save = |end, reg, offset| Save { end, reg, offset };
        let mut facts = UnwindFacts::default();
        facts.saves.push(save(1, 3, -8));
        facts.vectors.push(save(10, 22, 32));
        (facts.reserve, facts.reserve_end) = (48, 5);
        let codes = [10, 0x68, 2, 0, 5, 0x52, 1, 0x30];
        assert_eq!(encoded(facts, false), [&[1, 10, 4, 0][..], &codes].concat());
    }

    #[test]
    fn a_frame_register_is_set_after_the_allocation() {
        // push rbp (1); sub rsp, 48 (5); mov rbp, rsp (8)
        let mut facts = UnwindFacts::default();
        facts.saves.push(Save {
            end: 1,
            reg: 5,
            offset: -8,
        });
        (facts.reserve, facts.reserve_end) = (48, 5);
        facts.frame_register_end = 8;
        let codes = [8, 3, 5, 0x52, 1, 0x50];
        let expected = [&[1, 8, 3, 5][..], &codes, &[0, 0]].concat();
        assert_eq!(encoded(facts, false), expected);
    }

    #[test]
    fn large_frames_have_their_size_in_words() {
        let facts = |reserve| {
            let mut facts = UnwindFacts::default();
            (facts.reserve, facts.reserve_end) = (reserve, 7);
            facts
        };
        assert_eq!(encoded(facts(136), false), [1, 7, 2, 0, 7, 1, 17, 0]);
        let far = [1, 7, 3, 0, 7, 0x11, 0, 0, 0x10, 0, 0, 0];
        assert_eq!(encoded(facts(0x10_0000), false), far);
        // The handler's place follows an even number of codes.
        let handled = [25, 7, 1, 0, 7, 2, 0, 0, 0, 0, 0, 0];
        assert_eq!(encoded(facts(8), true), handled);
    }
}
