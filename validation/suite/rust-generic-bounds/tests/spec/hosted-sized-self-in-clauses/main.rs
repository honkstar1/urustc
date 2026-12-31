//! A tuple holds sized types. In a trait, `Self` may be unsized, but not in a
//! method with `where Self: Sized`. There, the other clauses can name a tuple
//! with a `Self` in it, wherever the two stand.

/// What `F: FnOnce(A, B) -> Out` is with the arguments as a tuple.
trait Apply<Args> {
    type Out;
    fn apply(self, args: Args) -> Self::Out;
}

trait Builder {
    fn describe(&self) -> String;

    fn when_some<T, F: Apply<(Self, T), Out = Self>>(self, value: Option<T>, with: F) -> Self
    where
        Self: Sized,
    {
        match value {
            Some(value) => with.apply((self, value)),
            None => self,
        }
    }

    /// `Copy` implies `Sized`.
    fn both<F>(self, with: F) -> F::Out
    where
        F: Apply<(Self, Self)>,
        Self: Copy,
    {
        with.apply((self, self))
    }

    #[cfg(unsized_self)]
    fn with<F: Apply<(Self, u32)>>(&self, _: F) {}
}

#[derive(Clone, Copy)]
struct Area {
    width: u32,
    height: u32,
}

impl Builder for Area {
    fn describe(&self) -> String {
        format!("{} by {}", self.width, self.height)
    }
}

struct Widen;

impl Apply<(Area, u32)> for Widen {
    type Out = Area;
    fn apply(self, (area, by): (Area, u32)) -> Area {
        Area {
            width: area.width + by,
            ..area
        }
    }
}

struct Stack;

impl Apply<(Area, Area)> for Stack {
    type Out = u32;
    fn apply(self, (above, below): (Area, Area)) -> u32 {
        above.height + below.height
    }
}

fn main() {
    let area = Area {
        width: 3,
        height: 2,
    };
    let wide = area.when_some(Some(4), Widen).when_some(None, Widen);
    let any: &dyn Builder = &wide;
    println!("{}", any.describe());
    println!("{}", wide.both(Stack));
}
