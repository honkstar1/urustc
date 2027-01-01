//! Each step gives the next one, of a type that only its bounds tell as long
//! as the number that the walk started with has no type.

use std::fmt::Debug;

trait Step: Sized {
    type Mark: Debug;
    type Next: Step<Mark = Self::Mark>;
    fn step(self) -> Self::Next;
    fn mark(&self) -> Self::Mark;
}

struct At<T>(T, u32);

impl<T: Copy + Debug> Step for At<T> {
    type Mark = (T, u32);
    type Next = At<T>;
    fn step(self) -> At<T> {
        At(self.0, self.1 + 1)
    }
    fn mark(&self) -> (T, u32) {
        (self.0, self.1)
    }
}

fn walk<T: Copy + Debug>(start: T) -> impl Step<Mark = (T, u32)> {
    At(start, 0)
}

fn main() {
    let end = walk(7)
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step()
        .step();
    println!("{:?}", end.mark());
    let (start, steps): (u8, u32) = walk(200).step().step().step().mark();
    println!("{start} {steps}");
    #[cfg(wrong_start)]
    let _: (bool, u32) = walk(1).step().step().step().mark();
}
