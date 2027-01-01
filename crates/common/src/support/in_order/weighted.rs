//! Items made on several threads, the heaviest first, and taken in order.

use super::{AHEAD, in_order};
use crate::compat::threads::{Threads, crew};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// What the threads share.
struct Flow<T> {
    admitted: usize,
    taken: usize,
    pending: usize,
    idle: usize,
    dispatched: VecDeque<bool>,
    ready: BinaryHeap<(u32, Reverse<usize>)>,
    /// Top global heavy outliers past the initial lookahead window,
    /// sorted ascending by weight so `.pop()` starts the heaviest first.
    early: Vec<(u32, usize)>,
    /// Sorted indices of items scheduled in `early`, so `admit` skips
    /// re-dispatching them when the sliding window catches up.
    early_indices: Vec<usize>,
    /// Completed results for early-dispatched items not yet admitted.
    early_done: HashMap<usize, T>,
    made: VecDeque<Option<T>>,
    spare: Vec<T>,
    ended: bool,
}

struct Shared<T> {
    flow: Mutex<Flow<T>>,
    made: Condvar,
    room: Condvar,
}

impl<T: Default> Shared<T> {
    fn flow(&self) -> MutexGuard<'_, Flow<T>> {
        self.flow.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What to make next, with an item to use again.
    fn pop_next(&self, flow: &mut Flow<T>) -> Option<(usize, T)> {
        if flow.pending == 0 && flow.early.is_empty() {
            return None;
        }
        let index = if flow.taken < flow.admitted && !flow.dispatched[0] {
            flow.dispatched[0] = true;
            flow.pending -= 1;
            flow.taken
        } else if flow.taken < flow.admitted
            && flow.made.front().is_none_or(Option::is_none)
            && let Some(pos) = flow.early.iter().position(|&(_, idx)| idx == flow.taken)
        {
            flow.early.swap_remove(pos);
            flow.taken
        } else if let Some((_, idx)) = flow.early.pop() {
            idx
        } else {
            loop {
                let (_, Reverse(idx)) = flow.ready.pop()?;
                if idx >= flow.taken {
                    let off = idx - flow.taken;
                    if off < flow.dispatched.len() && !flow.dispatched[off] {
                        flow.dispatched[off] = true;
                        flow.pending -= 1;
                        break idx;
                    }
                }
            }
        };
        let item = flow.spare.pop().unwrap_or_default();
        Some((index, item))
    }

    fn finish(&self, index: usize, item: T) {
        let mut flow = self.flow();
        if index < flow.taken {
            return;
        }
        if index >= flow.admitted {
            flow.early_done.insert(index, item);
            return;
        }
        let at = index - flow.taken;
        if flow.made.len() <= at {
            flow.made.resize_with(at + 1, || None);
        }
        flow.made[at] = Some(item);
        if at == 0 {
            self.made.notify_one();
        }
    }
}

/// Lets the other threads go when the one that takes the items stops, or one
/// that makes them panics.
struct End<'a, T: Default>(&'a Shared<T>, bool);
impl<T: Default> Drop for End<'_, T> {
    fn drop(&mut self) {
        if self.1 || std::thread::panicking() {
            self.0.flow().ended = true;
            self.0.made.notify_all();
            self.0.room.notify_all();
        }
    }
}

/// Lets in the items that may be made now: `ahead` of those taken, of `count`.
/// Returns how many have to be made yet.
fn admit<T>(flow: &mut Flow<T>, weights: &[u32], (ahead, count): (usize, usize)) -> usize {
    let target = (flow.taken + ahead).min(count);
    let mut added = 0;
    while flow.admitted < target {
        let idx = flow.admitted;
        flow.admitted += 1;
        if flow.early_indices.binary_search(&idx).is_ok() {
            flow.dispatched.push_back(true);
            if let Some(item) = flow.early_done.remove(&idx) {
                let at = idx - flow.taken;
                if flow.made.len() <= at {
                    flow.made.resize_with(at + 1, || None);
                }
                flow.made[at] = Some(item);
            }
            continue;
        }
        flow.dispatched.push_back(false);
        flow.ready.push((weights[idx], Reverse(idx)));
        flow.pending += 1;
        added += 1;
    }
    added
}

/// The `most` heaviest items past the first `ahead`, the heaviest last. They
/// start at once, or a heavy item near the end would leave all other threads
/// idle there. What is made of them is kept until its turn.
fn heaviest_beyond(ahead: usize, weights: &[u32], most: usize) -> Vec<(u32, usize)> {
    let mut top: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::with_capacity(most + 1);
    for (index, &weight) in weights.iter().enumerate().skip(ahead) {
        let lightest = top.peek().map(|&Reverse((weight, _))| weight);
        if weight == 0 || top.len() == most && lightest.is_none_or(|lightest| weight <= lightest) {
            continue;
        }
        if top.len() == most {
            top.pop();
        }
        top.push(Reverse((weight, index)));
    }
    let mut early: Vec<_> = top.into_iter().map(|Reverse(item)| item).collect();
    early.sort_unstable_by_key(|&(weight, index)| (weight, Reverse(index)));
    early
}

/// Makes the items `0..count` with `make` on up to `threads` threads and
/// passes each to `take` on this one, in order, scheduling heavier items
/// first within the sliding look-ahead window while always prioritizing the
/// next item to take so the consumer never stalls.
pub fn in_order_weighted<S, T: Default + Send, E>(
    threads: Threads,
    count: usize,
    weights: &[u32],
    state: impl Fn() -> S + Sync,
    make: impl Fn(&mut S, usize, &mut T) + Sync,
    mut take: impl FnMut(usize, &mut T) -> Result<(), E>,
) -> Result<(), E> {
    if count == 0 {
        return Ok(());
    }
    if threads == Threads::ONE || weights.len() != count {
        return in_order(threads, count, state, make, take);
    }
    let ahead = (AHEAD * threads.most()).max(1);
    let early = heaviest_beyond(ahead, weights, threads.most().saturating_mul(2));
    let mut early_indices: Vec<usize> = early.iter().map(|&(_, index)| index).collect();
    early_indices.sort_unstable();
    let mut flow = Flow {
        admitted: 0,
        taken: 0,
        pending: 0,
        idle: 0,
        dispatched: VecDeque::with_capacity(ahead),
        ready: BinaryHeap::with_capacity(ahead),
        early,
        early_indices,
        early_done: HashMap::new(),
        made: VecDeque::new(),
        spare: Vec::new(),
        ended: false,
    };
    admit(&mut flow, weights, (ahead, count));
    let shared = Shared {
        flow: Mutex::new(flow),
        made: Condvar::new(),
        room: Condvar::new(),
    };
    let work = || {
        let _end = End(&shared, false);
        let mut state = state();
        let mut flow = shared.flow();
        while !flow.ended && (flow.pending > 0 || !flow.early.is_empty() || flow.admitted < count) {
            if let Some((index, mut item)) = shared.pop_next(&mut flow) {
                drop(flow);
                make(&mut state, index, &mut item);
                shared.finish(index, item);
                flow = shared.flow();
            } else {
                flow.idle += 1;
                flow = shared
                    .room
                    .wait(flow)
                    .unwrap_or_else(PoisonError::into_inner);
                flow.idle -= 1;
            }
        }
    };
    crew(threads, count.saturating_sub(1), &work, |crew| {
        let _end = End(&shared, true);
        crew.grow();
        let mut own = None;
        for index in 0..count {
            let mut flow = shared.flow();
            let mut item = loop {
                if let Some(item) = flow.made.front_mut().and_then(Option::take) {
                    break item;
                }
                assert!(!flow.ended, "a thread making the items panicked");
                if let Some((work_idx, mut work_item)) = shared.pop_next(&mut flow) {
                    drop(flow);
                    let own = own.get_or_insert_with(&state);
                    make(own, work_idx, &mut work_item);
                    shared.finish(work_idx, work_item);
                    crew.grow();
                    flow = shared.flow();
                } else if crew.wants_tokens() {
                    let (guard, _) = shared
                        .made
                        .wait_timeout(flow, Duration::from_millis(5))
                        .unwrap_or_else(PoisonError::into_inner);
                    drop(guard);
                    crew.grow();
                    flow = shared.flow();
                } else {
                    flow = shared
                        .made
                        .wait(flow)
                        .unwrap_or_else(PoisonError::into_inner);
                }
            };
            flow.made.pop_front();
            flow.dispatched.pop_front();
            flow.taken = index + 1;
            let added = admit(&mut flow, weights, (ahead, count));
            let wake_all = added > 1 && flow.idle > 1;
            let wake_one = added > 0 && flow.idle > 0;
            drop(flow);
            if wake_all {
                shared.room.notify_all();
            } else if wake_one {
                shared.room.notify_one();
            }
            take(index, &mut item)?;
            shared.flow().spare.push(item);
        }
        Ok(())
    })
}
