// A direct `as &dyn Base` cast on a trait-object rvalue (such as
// `(arc.as_ref() as &dyn Any).downcast_ref::<T>()`) must upcast its vtable
// rather than reusing the subtrait vtable verbatim.

use std::any::Any;
use std::sync::Arc;

pub trait Base {
    fn tag(&self) -> usize;
}

pub trait Sub: Any + Base + Send + Sync {
    // Deliberately put a multi-arg sret method in slot 0 so calling slot 0 of
    // `dyn Sub` through `dyn Any::type_id` crashes or returns garbage if the
    // upcast is skipped.
    fn heavy(&self, a: usize, b: usize, c: usize) -> [usize; 8];
    fn label(&self) -> &'static str;
}

pub struct Holder(pub Arc<dyn Sub>);

impl Holder {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        (self.0.as_ref() as &dyn Any).downcast_ref::<T>()
    }

    pub fn base_tag(&self) -> usize {
        (self.0.as_ref() as &dyn Base).tag()
    }
}

pub fn borrow_sub(h: &Holder) -> &dyn Sub {
    h.0.as_ref()
}
