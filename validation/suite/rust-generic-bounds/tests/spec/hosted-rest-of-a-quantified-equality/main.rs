//! `L: for<'s> Lend<'s, Out = Part<'s, R>>` gives `R` the rest of a value that
//! also names the quantified lifetime. `R` has the lifetimes that it has there.

/// Lends a part of itself for as long as it is borrowed. `&'s Self` is only formed
/// where `Self: 's`, so an impl doesn't need to say that.
trait Lend<'s, Borrow = &'s Self> {
    type Out;
    fn lend(&'s self) -> Self::Out;
}

/// Some numbers, and a remark of any type.
struct Part<'s, R> {
    numbers: &'s [u32],
    remark: R,
}

struct Owner<R> {
    numbers: [u32; 4],
    remark: R,
}

impl<'s, R: Copy> Lend<'s> for Owner<R> {
    type Out = Part<'s, R>;
    fn lend(&'s self) -> Part<'s, R> {
        Part {
            numbers: &self.numbers[1..],
            remark: self.remark,
        }
    }
}

impl<'s, R: Copy> Lend<'s> for Part<'_, R> {
    type Out = Part<'s, R>;
    fn lend(&'s self) -> Part<'s, R> {
        Part {
            numbers: self.numbers,
            remark: self.remark,
        }
    }
}

struct Sheet<L>(L);

trait Summary {
    type Remark;
    fn sum(&self) -> u32;
    fn remark(&self) -> Self::Remark;
}

/// Nothing but the equality says what `R` is.
impl<R, L> Summary for Sheet<L>
where
    L: for<'s> Lend<'s, Out = Part<'s, R>>,
{
    type Remark = R;
    fn sum(&self) -> u32 {
        self.0.lend().numbers.iter().sum()
    }
    fn remark(&self) -> R {
        self.0.lend().remark
    }
}

fn noted(numbers: [u32; 4]) -> usize {
    // The remark borrows a local variable, so it isn't `'static`.
    let note = format!("{} numbers", numbers.len());
    let sheet = Sheet(Owner {
        numbers,
        remark: note.as_str(),
    });
    let part = Sheet(Part {
        numbers: &numbers[..2],
        remark: &note,
    });
    println!("{} {} {}", sheet.remark(), sheet.sum(), part.sum());
    part.remark().len()
}

#[cfg(escapes)]
fn escapes() {
    let remark;
    {
        let note = String::from("short");
        remark = Sheet(Owner {
            numbers: [1; 4],
            remark: note.as_str(),
        })
        .remark();
    }
    println!("{remark}");
}

fn main() {
    println!("{}", noted([5, 6, 7, 8]));
}
