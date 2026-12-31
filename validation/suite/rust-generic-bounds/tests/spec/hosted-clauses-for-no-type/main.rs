//! `for<'any> [()]: Never` names no parameter and does not hold. Below a
//! binder, that is no error where it is written. It makes an implementation
//! that never applies, which keeps two others apart.

trait Never {}

/// Builds a value of another type.
trait Template {
    type Output;
    fn build(&self) -> Self::Output;
}

impl<T: Clone + Unpin> Template for T {
    type Output = T;
    fn build(&self) -> T {
        self.clone()
    }
}

#[derive(Debug)]
struct Door {
    width: u32,
}

#[derive(Clone)]
struct DoorTemplate {
    steps: u32,
}

/// No `DoorTemplate` is `Unpin`, so the implementation above leaves it out.
impl Unpin for DoorTemplate where for<'any> [()]: Never {}

impl Template for DoorTemplate {
    type Output = Door;
    fn build(&self) -> Door {
        Door {
            width: self.steps * 10,
        }
    }
}

trait FromTemplate: Sized {
    type Template: Template<Output = Self>;
}

impl FromTemplate for Door {
    type Template = DoorTemplate;
}

impl FromTemplate for u32 {
    type Template = u32;
}

fn build<T: FromTemplate>(template: T::Template) -> T {
    template.build()
}

fn needs_unpin<T: Unpin>(value: T) -> T {
    value
}

#[cfg(used)]
fn used() -> DoorTemplate {
    needs_unpin(DoorTemplate { steps: 1 })
}

#[cfg(no_binder)]
impl Unpin for Door where [()]: Never {}

fn main() {
    let door: Door = build(DoorTemplate { steps: 9 });
    println!("{door:?} {}", door.width);
    println!("{}", needs_unpin(build::<u32>(5)));
}
