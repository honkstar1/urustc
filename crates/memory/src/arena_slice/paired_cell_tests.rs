use super::*;
use crate::arena_h::{Arena, MonotonicArenaStorage};
use crate::node::OptIdentSlot;
use crate::scratch_list_h::{ScratchStack, SmallList};

#[test]
fn paired_opt_child_list_and_noncopy_scratch_pass_miri() {
    let mut e1 = 10u32;
    let mut e2 = 20u32;
    let mut storage = MonotonicArenaStorage::new();
    let elems = storage.monotonic().as_arena_ref();
    let elems = elems.copy_slice_mut(&[&raw mut e1, &raw mut e2]).unwrap();
    let id1 = 100u64;
    // SAFETY: stack locals live through this test.
    let mut desigs = [unsafe { OptIdentSlot::new(&id1) }, OptIdentSlot::null()];
    let cell = PairedOptChildListCell::<u32, OptIdentSlot<u64>>::empty();
    assert!(cell.designators_slice().is_none());
    // SAFETY: `elems` and `desigs` both have length 2 and live for this test.
    unsafe {
        cell.set_pair(
            Slice::from_raw_parts(elems.as_mut_ptr(), 2),
            desigs.as_mut_ptr(),
        );
    }
    assert_eq!(cell.elements_len(), 2);
    let ds = cell.designators_slice().unwrap();
    assert_eq!(ds[0].get().copied(), Some(100));
    assert!(ds[1].get().is_none());
    // SAFETY: `elems` has length 2 and lives for this test.
    unsafe { cell.set_elements_only(Slice::from_raw_parts(elems.as_mut_ptr(), 1)) };
    assert!(cell.designators_slice().is_none());

    let stack = ScratchStack::<OptIdentSlot<u64>>::new();
    let mut arena = Arena::new();
    // SAFETY: the only frame of the stack.
    let moved = unsafe {
        stack.with_frame(|frame| {
            // SAFETY: `id1` lives for this test.
            frame.push(OptIdentSlot::new(&id1)).unwrap();
            frame.push(OptIdentSlot::null()).unwrap();
            // SAFETY: `arena` lives through this test.
            frame.take(&mut arena).unwrap()
        })
    };
    assert_eq!(moved.len(), 2);
    assert_eq!(moved.as_slice()[0].get().copied(), Some(100));
    assert!(moved.as_slice()[1].get().is_none());

    let mut sl = SmallList::<OptIdentSlot<u64>, 2>::new();
    // SAFETY: `id1` lives for this test.
    sl.push(unsafe { OptIdentSlot::new(&id1) }).unwrap();
    sl.push(OptIdentSlot::null()).unwrap();
    // SAFETY: `id1` lives for this test.
    sl.push(unsafe { OptIdentSlot::new(&id1) }).unwrap();
    // SAFETY: `arena` lives through this test.
    let moved2 = unsafe { sl.move_into_arena(&mut arena).unwrap() };
    assert_eq!(moved2.len(), 3);
    assert_eq!(moved2.as_slice()[2].get().copied(), Some(100));
}
