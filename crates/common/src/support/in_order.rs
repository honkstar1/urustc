//! Items made on several threads and taken in their order.
//!
//! What a phase makes for each function often depends on that function alone,
//! while the output must not depend on which function was done first. Here
//! the crew makes the items and the calling thread takes them one after the
//! other, so everything `take` does happens as on one thread.

use crate::compat::threads::{Threads, crew};
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

#[path = "in_order/weighted.rs"]
mod weighted;
pub use weighted::in_order_weighted;

/// Items made or being made ahead of the one to take next, for each thread.
/// Enough that a long item does not hold up the others.
const AHEAD: usize = 32;

struct Flow<T> {
    /// The first item no thread has begun, and the next to take.
    begun: usize,
    taken: usize,
    /// The items from `taken` on, as far as they are made.
    made: VecDeque<Option<T>>,
    /// Taken items, whose storage the next ones use.
    spare: Vec<T>,
    /// The taking thread has stopped, or a maker panicked.
    ended: bool,
}

struct Shared<T> {
    flow: Mutex<Flow<T>>,
    /// The next item to take is made.
    made: Condvar,
    /// Another item may be begun.
    room: Condvar,
    count: usize,
    ahead: usize,
}

impl<T: Default> Shared<T> {
    fn flow(&self) -> MutexGuard<'_, Flow<T>> {
        self.flow.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn may_begin(&self, flow: &Flow<T>) -> bool {
        flow.begun < self.count && flow.begun < flow.taken + self.ahead
    }

    /// Makes the next item no thread has begun.
    fn make(&self, mut flow: MutexGuard<'_, Flow<T>>, make: impl FnOnce(usize, &mut T)) {
        let index = flow.begun;
        flow.begun += 1;
        let mut item = flow.spare.pop().unwrap_or_default();
        drop(flow);
        make(index, &mut item);
        let mut flow = self.flow();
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

/// Ends the flow for the other threads when its owner leaves, by a panic too.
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

/// Makes the items `0..count` with `make` on up to `threads` threads and
/// passes each to `take` on this one, in order. A thread calls `state` first
/// and keeps what it returns for all it makes; `make` finds in an item what
/// an earlier one left there. Neither may show in what it makes, for which
/// items came before differs from run to run. The first failure is returned, and nothing
/// after it is taken. What `make` cannot do it leaves to `take`.
pub fn in_order<S, T: Default + Send, E>(
    threads: Threads,
    count: usize,
    state: impl Fn() -> S + Sync,
    make: impl Fn(&mut S, usize, &mut T) + Sync,
    mut take: impl FnMut(usize, &mut T) -> Result<(), E>,
) -> Result<(), E> {
    let shared = Shared {
        flow: Mutex::new(Flow {
            begun: 0,
            taken: 0,
            made: VecDeque::new(),
            spare: Vec::new(),
            ended: false,
        }),
        made: Condvar::new(),
        room: Condvar::new(),
        count,
        ahead: AHEAD * threads.most(),
    };
    let work = || {
        let _end = End(&shared, false);
        let mut state = state();
        let mut flow = shared.flow();
        while !flow.ended && flow.begun < count {
            if shared.may_begin(&flow) {
                shared.make(flow, |index, item| make(&mut state, index, item));
                flow = shared.flow();
            } else {
                flow = shared
                    .room
                    .wait(flow)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }
    };
    crew(threads, count.saturating_sub(1), &work, |crew| {
        let _end = End(&shared, true);
        crew.grow();
        let mut own = None;
        for index in 0..count {
            let mut flow = shared.flow();
            // The next item is ready, or this thread makes one meanwhile, or
            // it waits for the thread that is at it.
            let mut item = loop {
                if let Some(item) = flow.made.front_mut().and_then(Option::take) {
                    break item;
                }
                assert!(!flow.ended, "a thread making the items panicked");
                if shared.may_begin(&flow) {
                    let own = own.get_or_insert_with(&state);
                    shared.make(flow, |index, item| make(own, index, item));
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
            flow.taken = index + 1;
            drop(flow);
            shared.room.notify_one();
            take(index, &mut item)?;
            shared.flow().spare.push(item);
        }
        Ok(())
    })
}

/// How many items a thread checks before it asks for more. A check can take
/// less time than the asking.
const RUN: usize = 16;

/// What `make` makes of each of `0..count` on up to `threads` threads, in
/// their order, or the first failure.
pub fn map_each<T: Send, E: Send>(
    threads: Threads,
    count: usize,
    make: impl Fn(usize) -> Result<T, E> + Sync,
) -> Result<Vec<T>, E> {
    if threads == Threads::ONE {
        return (0..count).map(make).collect();
    }
    let mut all = Vec::with_capacity(count);
    in_order(
        threads,
        count.div_ceil(RUN),
        || (),
        |(), run, made: &mut Vec<Result<T, E>>| {
            let first = run * RUN;
            made.extend((first..count.min(first + RUN)).map(&make));
        },
        |_, made| {
            made.drain(..)
                .try_for_each(|item| item.map(|item| all.push(item)))
        },
    )?;
    Ok(all)
}

/// Checks the items `0..count` with `check` on up to `threads` threads and
/// returns the failure of the first that fails. `state` is as for
/// [`in_order`]: what a thread keeps may not decide what a check finds.
pub fn check_each<S, E: Send>(
    threads: Threads,
    count: usize,
    state: impl Fn() -> S + Sync,
    check: impl Fn(&mut S, usize) -> Result<(), E> + Sync,
) -> Result<(), E> {
    if threads == Threads::ONE {
        let mut state = state();
        return (0..count).try_for_each(|index| check(&mut state, index));
    }
    in_order(
        threads,
        count.div_ceil(RUN),
        state,
        |state, run, failure: &mut Option<E>| {
            let first = run * RUN;
            let mut run = first..count.min(first + RUN);
            *failure = run.find_map(|index| check(state, index).err());
        },
        |_, failure| failure.take().map_or(Ok(()), Err),
    )
}

#[cfg(test)]
mod tests {
    use super::{check_each, in_order, in_order_weighted, map_each};
    use crate::compat::threads::Threads;

    #[test]
    fn weighted_items_and_first_failure_come_in_order() {
        let weights: Vec<u32> = (0..500)
            .map(|i| if i % 37 == 0 { 10_000 } else { (i % 19) as u32 })
            .collect();
        for threads in [1, 2, 8] {
            let run = |fails: usize| {
                let mut taken = Vec::new();
                let result = in_order_weighted(
                    Threads::exactly(threads),
                    500,
                    &weights,
                    || 0u64,
                    |made, index, item: &mut Vec<usize>| {
                        *made += 1;
                        let steps = if index % 37 == 0 { 15_000 } else { 10 };
                        std::hint::black_box((0..steps).sum::<u64>());
                        item.clear();
                        item.extend(0..index % 7);
                    },
                    |index, item| {
                        assert_eq!(item.len(), index % 7);
                        if index >= fails && index % 3 == 0 {
                            return Err(index);
                        }
                        taken.push(index);
                        Ok(())
                    },
                );
                (result, taken)
            };
            assert_eq!(run(500), (Ok(()), (0..500).collect()));
            assert_eq!(run(250), (Err(252), (0..252).collect()));
        }
    }

    #[test]
    fn weighted_early_outliers_beyond_window_come_in_order() {
        // Larger than AHEAD * 8 = 256 so heavy late items exercise `early` / `early_done`.
        let count = 600;
        let weights: Vec<u32> = (0..count)
            .map(|i| {
                if i == 599 || i == 450 || i == 310 {
                    50_000
                } else {
                    (i % 13) as u32
                }
            })
            .collect();
        for threads in [1, 2, 8] {
            let mut taken = Vec::new();
            let result = in_order_weighted(
                Threads::exactly(threads),
                count,
                &weights,
                || 0u64,
                |made, index, item: &mut Vec<usize>| {
                    *made += 1;
                    let steps = if weights[index] > 1000 { 20_000 } else { 5 };
                    std::hint::black_box((0..steps).sum::<u64>());
                    item.clear();
                    item.push(index * 2 + 1);
                },
                |index, item| {
                    assert_eq!(item.as_slice(), &[index * 2 + 1]);
                    taken.push(index);
                    Ok::<(), usize>(())
                },
            );
            assert_eq!(result, Ok(()));
            assert_eq!(taken, (0..count).collect::<Vec<_>>());
        }
    }

    #[test]
    fn items_and_the_first_failure_come_in_order() {
        for threads in [1, 2, 8] {
            let run = |fails: usize| {
                let mut taken = Vec::new();
                let result = in_order(
                    Threads::exactly(threads),
                    1000,
                    || 0u64,
                    |made, index, item: &mut Vec<usize>| {
                        *made += 1;
                        // Uneven work, so that later items finish first.
                        let steps = if index % 97 == 0 { 20_000 } else { 10 };
                        std::hint::black_box((0..steps).sum::<u64>());
                        item.clear();
                        item.extend(0..index % 7);
                    },
                    |index, item| {
                        assert_eq!(item.len(), index % 7);
                        if index >= fails && index % 3 == 0 {
                            return Err(index);
                        }
                        taken.push(index);
                        Ok(())
                    },
                );
                (result, taken)
            };
            assert_eq!(run(1000), (Ok(()), (0..1000).collect()));
            assert_eq!(run(500), (Err(501), (0..501).collect()));
        }
    }

    #[test]
    fn the_first_item_that_fails_is_reported() {
        for threads in [1, 2, 8] {
            let run = |count: usize, fails: usize| {
                check_each(
                    Threads::exactly(threads),
                    count,
                    || (),
                    |(), index| match index >= fails {
                        true => Err(index),
                        false => Ok(()),
                    },
                )
            };
            assert_eq!(run(0, 0), Ok(()));
            assert_eq!(run(1000, 1000), Ok(()));
            assert_eq!(run(1000, 999), Err(999));
            assert_eq!(run(1000, 517), Err(517));
        }
    }

    #[test]
    fn what_is_made_of_each_item_comes_in_order() {
        for threads in [1, 2, 8] {
            let run = |count: usize, fails: usize| {
                map_each(Threads::exactly(threads), count, |index| {
                    if index >= fails {
                        Err(index)
                    } else {
                        Ok(index * 3)
                    }
                })
            };
            assert_eq!(run(0, 0), Ok(Vec::new()));
            assert_eq!(
                run(1001, 1001),
                Ok((0..1001).map(|index| index * 3).collect())
            );
            assert_eq!(run(1001, 700), Err(700));
        }
    }
}
