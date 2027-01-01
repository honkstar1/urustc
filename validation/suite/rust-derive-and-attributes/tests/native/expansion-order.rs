//! The order in which macros run, where each can see what ran before it.
#![allow(dead_code, unused_imports)]
use steps::{One, Two, mark, say};

/// This name is known only after everything else has expanded. Calls that had
/// to wait run from the last to the first, so this one comes after all others.
fn all() -> &'static str {
    the_steps!()
}

// What a macro leaves is expanded before what follows the macro.
say!(calls say!(inner); #[derive(One)] struct InCall; say!(last););
#[mark(say!(added);)]
fn marked() {
    say!(body);
}

// A derive's output comes before the next derive, and the item's own macros
// come after all of its derives.
#[derive(One, Two)]
#[one(say!(from_one); #[derive(Two)] struct FromOne;)]
#[two(say!(from_two);)]
struct Listed {
    field: say!(field u8),
}
#[derive(Clone, One)]
#[mark]
#[derive(Two)]
struct Stacked;

macro_rules! both {
    ($($given:tt)*) => {
        say!(before);
        $($given)*
        say!(after);
    };
}
both! { #[mark] struct Given; say!(given); }

mod inline {
    use super::*;
    say!(module);
    fn function(first: say!(parameter u8)) -> say!(result u8) {
        // The arguments of `concat!` are expanded when its turn comes.
        let _ = concat!(say!(text "a"), concat!(say!(nested "b")), say!(end "c"));
        #[derive(Two)]
        struct InBody;
        match first {
            say!(pattern 1) => say!(arm 2),
            _ => 3,
        }
    }
}

trait Named {
    say!(in_trait);
    #[mark]
    fn method() {
        say!(in_method);
    }
}

// The names on the right are not known yet. These wait for the next round.
late!(waits_first);
#[derive(LateDerive, One)]
struct Waits {
    field: say!(waiting_field u8),
}
#[late_mark]
fn waits_too() {
    late!(inside);
}
fn text() -> &'static str {
    // The whole call waits. Its arguments run again when it is its turn.
    concat!(say!(again "a"), late!(waiting_text "b"), say!(rest "c"))
}
// An import that a macro made counts from the next round on, even where it
// stands before the call.
say!(imports use steps::{say as late, mark as late_mark, Two as LateDerive};);
late!(waits_last);

// A glob import in a module that an attribute returned is such an import.
#[mark]
mod returned {
    use super::*;
    say!(in_returned);
    #[derive(One)]
    struct InReturned;
}

late!(names say!(made_late use steps::steps as the_steps;););

fn main() {
    // No name is missing here, so this is what ran in the first round.
    println!("{}", steps::steps!());
    println!("{}", all());
}
