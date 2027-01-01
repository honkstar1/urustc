// A large hosted function with many conditionally moved locals across
// sequential exits exercises uniform flagged drop planning without altering
// drop counts or reverse declaration drop order.
use std::cell::RefCell;
use std::hint::black_box;

thread_local! { static LOG: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) } }

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        LOG.with_borrow_mut(|log| log.push(self.0));
    }
}

fn take_log() -> Vec<u32> {
    LOG.with_borrow_mut(std::mem::take)
}

#[inline(never)]
fn unwrap_many(stop_init: u32, none_at: u32) -> Result<u32, u32> {
    let mut f0: Option<Loud> = None;
    let mut f1: Option<Loud> = None;
    let mut f2: Option<Loud> = None;
    let mut f3: Option<Loud> = None;
    let mut f4: Option<Loud> = None;
    let mut f5: Option<Loud> = None;
    let mut f6: Option<Loud> = None;
    let mut f7: Option<Loud> = None;
    let mut f8: Option<Loud> = None;
    let mut f9: Option<Loud> = None;
    let mut f10: Option<Loud> = None;
    let mut f11: Option<Loud> = None;
    let mut f12: Option<Loud> = None;
    let mut f13: Option<Loud> = None;
    let mut f14: Option<Loud> = None;
    let mut f15: Option<Loud> = None;
    let mut f16: Option<Loud> = None;
    let mut f17: Option<Loud> = None;

    macro_rules! fill {
        ($slot:ident, $id:expr) => {
            if stop_init == $id {
                return Err(100 + $id);
            }
            if none_at != $id {
                $slot = Some(Loud($id));
            }
        };
    }

    fill!(f0, 0);
    fill!(f1, 1);
    fill!(f2, 2);
    fill!(f3, 3);
    fill!(f4, 4);
    fill!(f5, 5);
    fill!(f6, 6);
    fill!(f7, 7);
    fill!(f8, 8);
    fill!(f9, 9);
    fill!(f10, 10);
    fill!(f11, 11);
    fill!(f12, 12);
    fill!(f13, 13);
    fill!(f14, 14);
    fill!(f15, 15);
    fill!(f16, 16);
    fill!(f17, 17);

    let mut sum = 0u32;
    macro_rules! unwrap_field {
        ($slot:ident, $id:expr) => {
            let v = match $slot {
                Some(v) => v,
                None => return Err(200 + $id),
            };
            sum += v.0;
        };
    }

    unwrap_field!(f0, 0);
    unwrap_field!(f1, 1);
    unwrap_field!(f2, 2);
    unwrap_field!(f3, 3);
    unwrap_field!(f4, 4);
    unwrap_field!(f5, 5);
    unwrap_field!(f6, 6);
    unwrap_field!(f7, 7);
    unwrap_field!(f8, 8);
    unwrap_field!(f9, 9);
    unwrap_field!(f10, 10);
    unwrap_field!(f11, 11);
    unwrap_field!(f12, 12);
    unwrap_field!(f13, 13);
    unwrap_field!(f14, 14);
    unwrap_field!(f15, 15);
    unwrap_field!(f16, 16);
    unwrap_field!(f17, 17);

    Ok(sum)
}

fn main() {
    for &(stop_init, none_at) in &[
        (0, 99),
        (5, 99),
        (17, 99),
        (99, 0),
        (99, 6),
        (99, 17),
        (99, 99),
    ] {
        let res = unwrap_many(black_box(stop_init), black_box(none_at));
        println!("({stop_init},{none_at}) => {res:?} {:?}", take_log());
    }
}
