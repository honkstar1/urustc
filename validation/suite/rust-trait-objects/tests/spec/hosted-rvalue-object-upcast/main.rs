use std::any::Any;
use std::sync::Arc;

use library::{Base, Holder, Sub, borrow_sub};

struct Alpha(usize);

impl Base for Alpha {
    fn tag(&self) -> usize {
        self.0 + 10
    }
}

impl Sub for Alpha {
    fn heavy(&self, a: usize, b: usize, c: usize) -> [usize; 8] {
        [self.0, a, b, c, 1, 2, 3, 4]
    }

    fn label(&self) -> &'static str {
        "alpha"
    }
}

struct Beta(&'static str);

impl Base for Beta {
    fn tag(&self) -> usize {
        self.0.len()
    }
}

impl Sub for Beta {
    fn heavy(&self, a: usize, b: usize, c: usize) -> [usize; 8] {
        [self.0.len(), a, b, c, 5, 6, 7, 8]
    }

    fn label(&self) -> &'static str {
        self.0
    }
}

#[cfg(unrelated_upcast)]
fn bad(h: &Holder) -> &dyn std::fmt::Display {
    h.0.as_ref() as &dyn std::fmt::Display
}

fn main() {
    let a = Holder(Arc::new(Alpha(32)));
    let b = Holder(Arc::new(Beta("carpenter")));

    let a_val = a.downcast_ref::<Alpha>().map(|x| x.0);
    let a_miss = a.downcast_ref::<Beta>().is_some();
    let b_val = b.downcast_ref::<Beta>().map(|x| x.0);
    let direct_any = (borrow_sub(&a) as &dyn Any)
        .downcast_ref::<Alpha>()
        .map(|x| x.0);
    let direct_base = (borrow_sub(&b) as &dyn Base).tag();

    println!("{a_val:?} {a_miss} {b_val:?} {direct_any:?} {} {direct_base}", a.base_tag());
}
