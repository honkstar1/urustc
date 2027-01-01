//! The tables of Microsoft's C++ runtime, `__CxxFrameHandler3`.
//!
//! A frame's unwind information names the handler and a `FuncInfo`: the unwind
//! states, each with the state after it and the routine that leaves it, and
//! which state each call is in. The runtime calls those routines with its own
//! frame on the stack and the function's frame in `rdx`, so each is a small
//! routine that passes the address of `env` to the function made for it.
//!
//! The try map names the `catch` handlers. The runtime calls one the same way,
//! and goes on at the address that it returns: here the landing pad of a call
//! in the `try`. Such a routine keeps `rdx` where `dispFrame` says, and has
//! the function's handler and `FuncInfo`, with a state of its own.
use super::windows_seh_runtime::symbol_named;
use super::*;
use crate::mir_h::{CxxHandler, CxxState, EhLanding, EhTables};

const HANDLER: &[u8] = crate::target_model_h::windows_runtime::CXX_FRAME_HANDLER;
/// Version 3 of `FuncInfo`, which has `EHFlags`.
const MAGIC: u32 = 0x1993_0522;
/// Only C++ exceptions reach the handlers.
const SYNCHRONOUS: u32 = 1;
/// The bytes of a `FuncInfo`.
const INFO: usize = 40;
/// `lea rcx, [rdx + slot]; jmp`: it has no frame, so it needs no unwind
/// information.
const THUNK: &[u8] = &[0x48, 0x8d, 0x8a, 0, 0, 0, 0, 0xe9, 0, 0, 0, 0];
/// A routine's room, its padding included.
const THUNK_SIZE: usize = 16;
/// Version 1 with a handler for exceptions and unwinds; a prologue of nine
/// bytes with one code: 40 bytes reserved. The handler's place follows.
const CATCH_UNWIND: &[u8] = &[0x19, 9, 1, 0, 9, 0x42, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/// `mov [rsp + 16], rdx; sub rsp, 40; lea rcx, [rdx + env]; call`
const CATCH_ENTRY: &[u8] = &[
    0x48, 0x89, 0x54, 0x24, 0x10, 0x48, 0x83, 0xec, 0x28, 0x48, 0x8d, 0x8a, 0, 0, 0, 0, 0xe8, 0, 0,
    0, 0,
];
/// `lea rax, [rip + after]; add rsp, 40; ret`
const CATCH_LEAVE: &[u8] = &[0x48, 0x8d, 0x05, 0, 0, 0, 0, 0x48, 0x83, 0xc4, 0x28, 0xc3];
/// Where the frame has the `rdx` of such a routine, from its stack pointer.
const DISP_FRAME: u32 = 56;
/// A routine's room, its padding included.
const CATCH_SIZE: usize = 48;

#[derive(Default)]
struct Frame {
    env: i32,
    help: i32,
    /// The start and end of each call, and the state it is in.
    calls: Vec<(u32, u32, i32)>,
    /// Each with the place of what its action gets the address of.
    states: Vec<(CxxState, i32)>,
    /// The handlers of the tries with a call, inner ones first, each with the
    /// place after its `try` and the caught object's place or zero.
    handlers: Vec<(CxxHandler, u32, i32)>,
}

/// A relocation against a symbol that the object has only at its end.
struct Fixup {
    section: u32,
    offset: u64,
    /// The symbol, or `kNoId` for `__CxxFrameHandler3`.
    symbol: u32,
    /// The displacement of a `call`, and otherwise an image-relative address.
    call: bool,
}

#[derive(Default)]
pub(super) struct CxxTables {
    frames: Vec<Frame>,
    fixups: Vec<Fixup>,
    /// The section of the routines of functions that are in no group.
    thunks: u32,
}

impl CxxTables {
    /// The functions that the tables of `frame` name: no code does.
    pub(super) fn routines(&self, frame: u32) -> impl Iterator<Item = u32> + '_ {
        let frame = &self.frames[frame as usize];
        let actions = frame.states.iter().map(|(state, _)| state.action);
        let handlers = frame.handlers.iter().map(|(handler, ..)| handler.function);
        actions.chain(handlers).filter(|&symbol| symbol != kNoId)
    }

    /// The type descriptors that the tables name.
    pub(super) fn descriptors(&self) -> impl Iterator<Item = u32> + '_ {
        let handlers = self.frames.iter().flat_map(|frame| &frame.handlers);
        handlers.map(|(handler, ..)| handler.r#type)
    }

    /// Notes the frame of the function just emitted. Zero if no call of it is
    /// in a state, and otherwise one more than the frame's number.
    pub(super) fn note(&mut self, facts: &UnwindFacts, eh: &EhTables) -> Result<u32, Error> {
        let mut calls = Vec::new();
        let mut guarded = false;
        for call in &facts.calls {
            let mut state = -1;
            if call.landing != 0 {
                let landing = &eh.tables.landings[call.landing as usize - 1];
                // A landing pad without a mark has nothing to do, and neither
                // has a pad around it.
                if landing.count != 0 && eh.tables.filters[landing.first as usize] != 0 {
                    let Some(found) = state_of(eh, landing) else {
                        return Err(BackendError::from_cstr(
                            c"x86_64-pc-windows-msvc: a call with a landing pad of no unwind state",
                        )?
                        .into());
                    };
                    state = found as i32;
                    guarded = true;
                }
            }
            vector::push(&mut calls, (call.begin, call.end, state))?;
        }
        if !guarded {
            return Ok(0);
        }
        let mut handlers = Vec::new();
        for &handler in &eh.cxx_handlers {
            // Without a call in the `try` nothing is thrown that it could catch.
            let inside =
                |&(_, _, state): &(u32, u32, i32)| state >= handler.low && state <= handler.high;
            if !calls.iter().any(inside) {
                continue;
            }
            // The pad of the `try` itself, whether a call has it or not.
            let after = eh
                .tables
                .landings
                .iter()
                .position(|landing| state_of(eh, landing) == Some(handler.low as usize));
            let Some(after) = after else {
                return Err(BackendError::from_cstr(
                    c"x86_64-pc-windows-msvc: a `try` without a landing pad",
                )?
                .into());
            };
            let after = facts.pads[after];
            let slot = usize::try_from(handler.slot).map_or(0, |at| facts.cxx_slots[at]);
            vector::push(&mut handlers, (handler, after, slot))?;
        }
        handlers.sort_by_key(|(handler, ..)| std::cmp::Reverse(handler.low));
        let mut states = Vec::new();
        for &state in &eh.cxx_states {
            vector::push(&mut states, (state, facts.cxx_slots[state.slot as usize]))?;
        }
        let frame = Frame {
            env: facts.cxx_slots[0],
            help: facts.cxx_slots[1],
            calls,
            states,
            handlers,
        };
        vector::push(&mut self.frames, frame)?;
        Ok(self.frames.len() as u32)
    }
}

/// The state whose mark the pad of `landing` has.
fn state_of(eh: &EhTables, landing: &EhLanding) -> Option<usize> {
    if landing.count == 0 {
        return None;
    }
    let filter = eh.tables.filters[landing.first as usize];
    let at = usize::try_from(filter - 1).ok()?;
    let mark = *eh.tables.types.get(at)?;
    eh.cxx_states.iter().position(|state| state.mark == mark)
}

/// Where a function's tables go.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub frame: u32,
    pub range: CodeRange,
    pub comdat: bool,
    pub functions: u32,
    pub frames: u32,
}

impl ObjectCompiler<'_> {
    fn image_relative(
        &mut self,
        section: u32,
        offset: usize,
        target_section: u32,
        addend: u64,
    ) -> Result<(), BadAlloc> {
        let relocation = UnwindRelocation {
            section,
            offset: offset as u64,
            cell: kNoCell,
            target_section,
            addend: addend as i64,
        };
        vector::push(&mut self.unwind_relocations_, relocation)
    }

    /// Appends the `FuncInfo` of a function and what it leads to. The four
    /// zero bytes at the end of its unwind information are the handler's place.
    pub(super) fn place_cxx_tables(
        &mut self,
        out: &mut ObjectFile,
        place: Place,
    ) -> Result<(), Error> {
        let frame = std::mem::take(&mut self.cxx_.frames[place.frame as usize]);
        let text = place.range.section;
        let base = place.range.base;
        let mut map = vec![(base, -1)];
        for &(begin, _, state) in &frame.calls {
            if map.last().is_some_and(|&(_, last)| last != state) {
                vector::push(&mut map, (base + u64::from(begin) + 1, state))?;
            }
        }
        // The routines of the handlers follow the function, in its section.
        let routines = out.sections[text as usize].bytes.len().next_multiple_of(16);
        for (at, (handler, ..)) in frame.handlers.iter().enumerate() {
            let start = (routines + at * CATCH_SIZE) as u64;
            vector::push(&mut map, (start, handler.high + 1))?;
        }
        // The tries, each the run of handlers with one `low`.
        let mut tries: Vec<(usize, usize)> = Vec::new();
        for (at, (handler, ..)) in frame.handlers.iter().enumerate() {
            match tries.last_mut() {
                Some(run) if frame.handlers[run.0].0.low == handler.low => run.1 += 1,
                _ => vector::push(&mut tries, (at, 1))?,
            }
        }
        let bytes = &mut out.sections[place.frames as usize].bytes;
        let handler = bytes.len() - 4;
        vector::push(
            &mut self.cxx_.fixups,
            Fixup {
                section: place.frames,
                offset: handler as u64,
                symbol: kNoId,
                call: false,
            },
        )?;
        let pointer = bytes.len();
        let info = pointer + 4;
        let unwind = info + INFO;
        let addresses = unwind + frame.states.len() * 8;
        let blocks = addresses + map.len() * 8;
        let catches = blocks + tries.len() * 20;
        let catch_unwind = catches + frame.handlers.len() * 20;
        let words = [
            MAGIC,
            frame.states.len() as u32,
            0,
            tries.len() as u32,
            0,
            map.len() as u32,
            0,
            frame.help as u32,
            0,
            SYNCHRONOUS,
        ];
        vector::insert_copy(bytes, &[0; 4])?;
        for word in words {
            vector::insert_copy(bytes, &word.to_le_bytes())?;
        }
        for (state, _) in &frame.states {
            vector::insert_copy(bytes, &state.next.to_le_bytes())?;
            vector::insert_copy(bytes, &[0; 4])?;
        }
        for &(_, state) in &map {
            vector::insert_copy(bytes, &[0; 4])?;
            vector::insert_copy(bytes, &state.to_le_bytes())?;
        }
        for &(first, count) in &tries {
            let (CxxHandler { low, high, .. }, ..) = frame.handlers[first];
            for word in [low, high, high + 1, count as i32, 0] {
                vector::insert_copy(bytes, &word.to_le_bytes())?;
            }
        }
        for &(handler, _, slot) in &frame.handlers {
            for word in [handler.adjectives, 0, slot as u32, 0, DISP_FRAME] {
                vector::insert_copy(bytes, &word.to_le_bytes())?;
            }
        }
        if !frame.handlers.is_empty() {
            vector::insert_copy(bytes, CATCH_UNWIND)?;
        }
        out.sections[place.frames as usize].size = bytes.len() as u64;
        let frames = place.frames;
        self.image_relative(frames, pointer, frames, info as u64)?;
        self.image_relative(frames, info + 8, frames, unwind as u64)?;
        self.image_relative(frames, info + 24, frames, addresses as u64)?;
        if !tries.is_empty() {
            self.image_relative(frames, info + 16, frames, blocks as u64)?;
            for (at, &(first, _)) in tries.iter().enumerate() {
                let array = catches + first * 20;
                self.image_relative(frames, blocks + at * 20 + 16, frames, array as u64)?;
            }
            vector::push(
                &mut self.cxx_.fixups,
                Fixup {
                    section: frames,
                    offset: (catch_unwind + 8) as u64,
                    symbol: kNoId,
                    call: false,
                },
            )?;
            self.image_relative(frames, catch_unwind + 12, frames, info as u64)?;
        }
        for (at, &(handler, ..)) in frame.handlers.iter().enumerate() {
            let entry = catches + at * 20;
            if handler.r#type != kNoId {
                vector::push(
                    &mut self.cxx_.fixups,
                    Fixup {
                        section: frames,
                        offset: (entry + 4) as u64,
                        symbol: handler.r#type,
                        call: false,
                    },
                )?;
            }
            let routine = (routines + at * CATCH_SIZE) as u64;
            self.image_relative(frames, entry + 12, text, routine)?;
        }
        self.place_cxx_catches(out, place, &frame, routines, catch_unwind)?;
        // Only now: the handler's data follows the handler at once.
        let (thunks, first) = self.place_cxx_thunks(out, place, &frame)?;
        let mut thunk = first as u64;
        for (at, (state, _)) in frame.states.iter().enumerate() {
            if state.action != kNoId {
                self.image_relative(frames, unwind + at * 8 + 4, thunks, thunk)?;
                thunk += THUNK_SIZE as u64;
            }
        }
        for (at, &(address, _)) in map.iter().enumerate() {
            self.image_relative(frames, addresses + at * 8, text, address)?;
        }
        Ok(())
    }

    /// One routine for each state. Returns their section and the first one's
    /// place in it.
    fn place_cxx_thunks(
        &mut self,
        out: &mut ObjectFile,
        place: Place,
        frame: &Frame,
    ) -> Result<(u32, usize), Error> {
        let section = if place.comdat || self.cxx_.thunks == 0 {
            let section = out.add_section_name(c".text", SectionKind::Text, 16)?;
            if place.comdat {
                vector::push(&mut self.group_members_, (place.range.symbol, section))?;
            } else {
                self.cxx_.thunks = section;
            }
            section
        } else {
            self.cxx_.thunks
        };
        let first = out.sections[section as usize].bytes.len();
        for (state, slot) in frame
            .states
            .iter()
            .filter(|(state, _)| state.action != kNoId)
        {
            let code = &mut out.sections[section as usize].bytes;
            let start = code.len();
            vector::insert_copy(code, THUNK)?;
            code[start + 3..start + 7].copy_from_slice(&slot.to_le_bytes());
            vector::resize(code, start + THUNK_SIZE, 0xcc)?;
            out.sections[section as usize].size = (start + THUNK_SIZE) as u64;
            vector::push(
                &mut self.cxx_.fixups,
                Fixup {
                    section,
                    offset: (start + THUNK.len() - 4) as u64,
                    symbol: state.action,
                    call: true,
                },
            )?;
        }
        Ok((section, first))
    }

    /// One routine of `CATCH_SIZE` bytes for each handler, from `routines` on
    /// in the function's section.
    fn place_cxx_catches(
        &mut self,
        out: &mut ObjectFile,
        place: Place,
        frame: &Frame,
        routines: usize,
        unwind: usize,
    ) -> Result<(), Error> {
        if frame.handlers.is_empty() {
            return Ok(());
        }
        let text = place.range.section;
        let code = &mut out.sections[text as usize].bytes;
        vector::resize(code, routines, 0xcc)?;
        for &(handler, after, _) in &frame.handlers {
            let code = &mut out.sections[text as usize].bytes;
            let start = code.len();
            vector::insert_copy(code, CATCH_ENTRY)?;
            code[start + 12..start + 16].copy_from_slice(&frame.env.to_le_bytes());
            vector::insert_copy(code, CATCH_LEAVE)?;
            let end = code.len();
            let next = start + CATCH_ENTRY.len() + 7;
            let distance = (place.range.base + u64::from(after)) as i64 - next as i64;
            code[next - 4..next].copy_from_slice(&(distance as i32).to_le_bytes());
            vector::resize(code, start + CATCH_SIZE, 0xcc)?;
            vector::push(
                &mut self.cxx_.fixups,
                Fixup {
                    section: text,
                    offset: (start + CATCH_ENTRY.len() - 4) as u64,
                    symbol: handler.function,
                    call: true,
                },
            )?;
            let list = &mut out.sections[place.functions as usize];
            let entry = list.bytes.len();
            vector::insert_copy(&mut list.bytes, &[0; 12])?;
            list.size = list.bytes.len() as u64;
            self.image_relative(place.functions, entry, text, start as u64)?;
            self.image_relative(place.functions, entry + 4, text, end as u64)?;
            self.image_relative(place.functions, entry + 8, place.frames, unwind as u64)?;
        }
        let section = &mut out.sections[text as usize];
        section.size = section.bytes.len() as u64;
        Ok(())
    }

    /// Adds the relocations that name symbols, and the routine
    /// `__urc_eh_here` if the object calls it.
    pub(super) fn finish_cxx_tables(
        &mut self,
        p: &Program,
        out: &mut ObjectFile,
    ) -> Result<(), Error> {
        if let Some(symbol) = symbol_named(out, b"__urc_eh_here") {
            let text = out.add_section_name(c".text", SectionKind::Text, 16)?;
            vector::insert_copy(&mut out.sections[text as usize].bytes, &[0xc3])?;
            out.sections[text as usize].size = 1;
            let own = &mut out.symbols[symbol as usize];
            own.section = text;
            own.size = 1;
            own.binding = Binding::Local;
            own.r#type = SymbolType::Function;
        }
        let fixups = std::mem::take(&mut self.cxx_.fixups);
        if fixups.is_empty() {
            return Ok(());
        }
        let handler = match symbol_named(out, HANDLER) {
            Some(symbol) => symbol,
            None => {
                let name = out.add_string(HANDLER)?;
                out.add_symbol(&object::Symbol {
                    name,
                    binding: Binding::Global,
                    r#type: SymbolType::Function,
                    ..object::Symbol::default()
                })?
            }
        };
        for fixup in fixups {
            let call = fixup.call;
            let relocation = object::Relocation {
                offset: fixup.offset,
                r#type: if call {
                    object::R_X86_64_PC32
                } else {
                    object::R_COFF_ADDR32NB
                },
                symbol: if fixup.symbol != kNoId {
                    self.object_symbol(p, out, fixup.symbol)?
                } else {
                    handler
                },
                addend: if call { -4 } else { 0 },
            };
            vector::push(
                &mut out.sections[fixup.section as usize].relocations,
                relocation,
            )?;
        }
        Ok(())
    }
}
