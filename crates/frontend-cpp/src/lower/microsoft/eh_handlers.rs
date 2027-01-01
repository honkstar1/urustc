//! Makes functions of the `catch` handlers of a body.
//!
//! The runtime calls a handler with its own frame on the stack, as it calls an
//! unwind action, so the blocks from a handler's test to each way out of it
//! become a function that reaches the parent's slots through `env`. It notes
//! which way it took in `caught`, and the parent goes on from there in the
//! landing pad of the `try` (`eh_outlining`).
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Instruction, SymbolId, Value};
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind};
use super::microsoft_eh_outlining_cpp::EhCall;
use super::seh_outlining_cpp::{Draft, Failure};
use std::collections::{BTreeMap, BTreeSet};

const LOST: Failure = c"unsupported for x86_64-pc-windows-msvc: a catch handler in this form";

/// One handler.
pub(crate) struct Catch {
    /// Of the type it takes, `None` for `...`.
    pub r#type: Option<SymbolId>,
    pub adjectives: i64,
    /// The variable's slot, if the runtime fills one.
    pub slot: Option<u32>,
    /// The copies of its blocks, the entry first.
    pub blocks: Vec<usize>,
    /// The variable's slot and `caught`, which the parent shares.
    pub shared: Vec<u32>,
    /// The number that the handler writes in `caught` on each way out, and
    /// the block of the parent that goes on there.
    pub exits: Vec<(i64, usize)>,
}

/// The test of one handler, in the block that ends with it.
pub(crate) struct Test {
    pub handler: usize,
    /// Where an exception that the handler does not take goes on.
    pub next: usize,
}

#[derive(Default)]
pub(crate) struct Handlers {
    pub catches: Vec<Catch>,
    /// By the block of the test, as it was before the handlers left.
    pub tests: BTreeMap<usize, Test>,
    /// The slot that the handlers write their way out to.
    pub caught: u32,
}

struct Site {
    at: usize,
    r#type: Option<SymbolId>,
    adjectives: i64,
    slot: Option<u32>,
    body: usize,
    next: usize,
}

fn called(inst: &Instruction, calls: &dyn Fn(SymbolId) -> EhCall) -> EhCall {
    if inst.op == Opcode::Call && inst.ops[0].kind == ValueKind::Symbol {
        calls(inst.ops[0].index)
    } else {
        EhCall::Other
    }
}

/// The test at the end of `block`: the call, the comparison of its result
/// and the branch.
fn site(
    draft: &Draft,
    block: usize,
    calls: &dyn Fn(SymbolId) -> EhCall,
) -> Result<Option<Site>, Failure> {
    let list = &draft.blocks[block];
    let Some(at) = list
        .iter()
        .position(|inst| called(inst, calls) == EhCall::Catch)
    else {
        return Ok(None);
    };
    let [call, compare, branch] = list[at..] else {
        return Err(LOST);
    };
    let arguments = draft.base.operands[draft.operands(&call)].to_vec();
    if branch.op != Opcode::Branch || compare.op != Opcode::Compare || arguments.len() != 3 {
        return Err(LOST);
    }
    let literal = |value: Value| draft.base.literals[value.index as usize].low as i64;
    let slot = match arguments[2].kind {
        ValueKind::Temp => {
            let address = list[..at]
                .iter()
                .find(|inst| inst.result == arguments[2].index && inst.op == Opcode::Addr)
                .ok_or(LOST)?;
            Some(address.ops[0].index)
        }
        _ => None,
    };
    Ok(Some(Site {
        at,
        r#type: (arguments[0].kind == ValueKind::Symbol).then_some(arguments[0].index),
        adjectives: literal(arguments[1]),
        slot,
        body: branch.ops[1].index as usize,
        next: branch.ops[2].index as usize,
    }))
}

impl Draft {
    /// Every block that `from` can reach, its landing pads included.
    pub(super) fn live(&self, from: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::from([from]);
        let mut work = vec![from];
        while let Some(block) = work.pop() {
            for inst in &self.blocks[block] {
                for (_, value) in self.each(inst) {
                    if value.kind == ValueKind::Block && seen.insert(value.index as usize) {
                        work.push(value.index as usize);
                    }
                }
            }
        }
        seen
    }

    /// A copy of `inst` with operands of its own.
    fn own(&mut self, mut inst: Instruction) -> Instruction {
        let others = self.base.operands[self.operands(&inst)].to_vec();
        inst.extra_first = self.base.operands.len() as u32;
        self.base.operands.extend(others);
        inst
    }
}

/// One handler's blocks as they are copied out.
struct Region<'a> {
    calls: &'a dyn Fn(SymbolId) -> EhCall,
    /// By a block of the parent: its copy, and how many handlers inside this
    /// one it is in.
    copies: BTreeMap<usize, (usize, u32)>,
    work: Vec<usize>,
    order: Vec<usize>,
    /// The blocks of the parent after each way out, with the number that the
    /// handler writes for it.
    exits: Vec<(i64, usize)>,
}

impl Region<'_> {
    fn copy(
        &mut self,
        draft: &mut Draft,
        block: usize,
        depth: u32,
        name: u32,
    ) -> Result<usize, Failure> {
        if let Some(&(copy, known)) = self.copies.get(&block) {
            return if known == depth { Ok(copy) } else { Err(LOST) };
        }
        let copy = draft.block(name);
        self.copies.insert(block, (copy, depth));
        self.work.push(block);
        self.order.push(copy);
        Ok(copy)
    }

    /// Fills the copy of `block`.
    fn fill(
        &mut self,
        draft: &mut Draft,
        block: usize,
        caught: Value,
        code: &mut i64,
        name: u32,
    ) -> Result<(), Failure> {
        let (copy, mut depth) = self.copies[&block];
        let test = site(draft, block, self.calls)?.map(|site| site.body);
        let mut list = Vec::new();
        for at in 0..draft.blocks[block].len() {
            let inst = draft.blocks[block][at];
            if called(&inst, self.calls) == EhCall::Leave {
                if depth != 0 {
                    depth -= 1;
                } else {
                    let rest = draft.block(name);
                    draft.blocks[rest] = draft.blocks[block].split_off(at + 1);
                    draft.blocks[block].pop();
                    let word = Type::scalar(TypeKind::I32);
                    let mut store = make_instruction(Opcode::Store, word);
                    *code += 1;
                    store.ops = [draft.integer(*code), caught, Value::none()];
                    list.push(store);
                    list.push(make_instruction(
                        Opcode::Return,
                        Type::scalar(TypeKind::Void),
                    ));
                    self.exits.push((*code, rest));
                    break;
                }
            }
            let mut inst = draft.own(inst);
            // A handler returns nothing; only code that nothing reaches
            // returns from the function without leaving the handler first.
            if inst.op == Opcode::Return {
                inst = make_instruction(Opcode::Return, Type::scalar(TypeKind::Void));
            }
            for (place, value) in draft.each(&inst) {
                if value.kind != ValueKind::Block {
                    continue;
                }
                let target = value.index as usize;
                let inside = depth + u32::from(test == Some(target));
                let to = self.copy(draft, target, inside, name)?;
                draft.set(&mut inst, place, Value::block(to as u32));
            }
            list.push(inst);
        }
        draft.blocks[copy] = list;
        Ok(())
    }
}

/// Moves the handlers of `draft` out of it. Handlers inside one stay in its
/// copy, for the turn of that function.
pub(crate) fn extract(
    draft: &mut Draft,
    names: [u32; 2],
    calls: &dyn Fn(SymbolId) -> EhCall,
) -> Result<Handlers, Failure> {
    let mut sites = BTreeMap::new();
    for &block in &draft.layout {
        if let Some(site) = site(draft, block, calls)? {
            sites.insert(block, site);
        }
    }
    let mut found = Handlers::default();
    if sites.is_empty() {
        return Ok(found);
    }
    // Those inside another handler are not this function's.
    let mut inner = BTreeSet::new();
    for site in sites.values() {
        let mut work = vec![(site.body, 0u32)];
        let mut seen = BTreeSet::from([site.body]);
        while let Some((block, mut depth)) = work.pop() {
            let test = sites.get(&block).map(|site| site.body);
            if test.is_some() {
                inner.insert(block);
            }
            for inst in &draft.blocks[block] {
                if called(inst, calls) == EhCall::Leave {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                for (_, value) in draft.each(inst) {
                    let target = value.index as usize;
                    if value.kind == ValueKind::Block && seen.insert(target) {
                        work.push((target, depth + u32::from(test == Some(target))));
                    }
                }
            }
        }
    }
    let caught = draft.slot(names[0], Type::scalar(TypeKind::I32));
    let mut code = 0;
    for (block, site) in sites {
        if inner.contains(&block) {
            continue;
        }
        let mut region = Region {
            calls,
            copies: BTreeMap::new(),
            work: Vec::new(),
            order: Vec::new(),
            exits: Vec::new(),
        };
        region.copy(draft, site.body, 0, names[1])?;
        while let Some(from) = region.work.pop() {
            region.fill(draft, from, caught, &mut code, names[1])?;
        }
        // Only the states still walk the tests: nothing of the parent runs them.
        draft.blocks[block].truncate(site.at);
        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        jump.ops[0] = Value::block(site.next as u32);
        draft.blocks[block].push(jump);
        found.tests.insert(
            block,
            Test {
                handler: found.catches.len(),
                next: site.next,
            },
        );
        let mut shared = vec![caught.index];
        shared.extend(site.slot);
        found.catches.push(Catch {
            r#type: site.r#type,
            adjectives: site.adjectives,
            slot: site.slot,
            blocks: region.order,
            shared,
            exits: region.exits,
        });
    }
    found.caught = caught.index;
    // Only now is it known what the parent still runs.
    let entry = draft.layout[0];
    let mut live = draft.live(entry);
    for catch in &found.catches {
        for &(_, rest) in &catch.exits {
            live.extend(draft.live(rest));
        }
    }
    for at in 0..draft.blocks.len() {
        let copied = found.catches.iter().any(|catch| catch.blocks.contains(&at));
        if !live.contains(&at) && !copied {
            draft.blocks[at].clear();
        }
    }
    let mut layout: Vec<usize> = draft
        .layout
        .iter()
        .copied()
        .filter(|block| live.contains(block))
        .collect();
    let had: BTreeSet<usize> = layout.iter().copied().collect();
    layout.extend(live.iter().copied().filter(|block| !had.contains(block)));
    for catch in &found.catches {
        layout.extend(&catch.blocks);
    }
    draft.layout = layout;
    Ok(found)
}
