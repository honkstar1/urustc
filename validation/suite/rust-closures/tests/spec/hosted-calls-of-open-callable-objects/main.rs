//! A closure's parameter can be a callable object whose own arguments are still
//! open: `|apply: &mut dyn FnMut(&dyn Rule<_, Out = _>)|`. Its signature has the
//! right shape, so `apply(&Double)` type checks. Later uses fill the gaps.

trait Rule<I> {
    type Out;
    fn run(&self, input: I) -> Self::Out;
}

struct Double;

impl Rule<u32> for Double {
    type Out = u64;
    fn run(&self, input: u32) -> u64 {
        u64::from(input) * 2
    }
}

struct Length;

impl<'t> Rule<&'t str> for Length {
    type Out = usize;
    fn run(&self, input: &'t str) -> usize {
        input.len()
    }
}

/// Lets `choose` pick the rule without naming its type in the result.
fn with_rule<I: Copy, O>(
    input: I,
    mut choose: impl FnMut(&mut dyn FnMut(&dyn Rule<I, Out = O>)),
) -> Vec<O> {
    let mut out = Vec::new();
    choose(&mut |rule| out.push(rule.run(input)));
    out
}

fn main() {
    let doubled = with_rule(4, |apply: &mut dyn FnMut(&dyn Rule<_, Out = _>)| {
        apply(&Double);
        apply(&Double);
    });
    println!("{doubled:?}");
    println!(
        "{:?}",
        with_rule(
            "four",
            |apply: &mut dyn FnMut(&dyn Rule<_, Out = _>)| apply(&Length)
        )
    );

    // The input of the object inside is known once `each` is called.
    let each = |show: &dyn Fn(&u8, Option<_>) -> String| {
        let local = 3;
        show(&local, None) + &show(&5, Some(local))
    };
    println!(
        "{}",
        each(&|value, more: Option<u8>| format!("{value} {more:?};"))
    );

    #[cfg(kept)]
    {
        let mut kept: Vec<&u8> = Vec::new();
        let give = |take: &mut dyn FnMut(&u8, Option<_>)| {
            let local = 3;
            take(&local, None);
        };
        give(&mut |value, _: Option<u8>| kept.push(value));
        println!("{kept:?}");
    }
    #[cfg(count)]
    each(&|value: &u8| format!("{value}"));
}
