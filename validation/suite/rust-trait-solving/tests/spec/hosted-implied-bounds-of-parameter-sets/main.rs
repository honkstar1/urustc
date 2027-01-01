//! `fn f(set: Other<Query<&T>>)` with a field `P::State` and `impl<D: 'static>
//! Param for Query<D>` is an error: nothing says that the elided lifetime is
//! `'static`. For the `ParamSet` of `bevy_ecs`, rustc takes that as implied.

use bevy_ecs::{OtherSet, ParamSet, Query};

fn names(set: ParamSet<Query<&str>>) -> usize {
    set.count()
}

fn both(set: &mut ParamSet<(Query<&str>, Query<(u8, &u32)>)>) -> usize {
    set.count() * 10
}

/// It is implied of every lifetime that the set names, and callers prove it.
fn kept<'a>(set: ParamSet<Query<&'a str>>, name: &'a str) -> &'static str {
    set.0.push(name);
    set.0[0]
}

struct Systems(usize);

impl Systems {
    fn run<T>(&self, set: ParamSet<Query<&T>>) -> usize {
        set.count() * self.0
    }
}

fn written(set: OtherSet<Query<&'static str>>) -> usize {
    set.count()
}

#[cfg(other_name)]
fn elided(set: OtherSet<Query<&str>>) -> usize {
    set.count()
}

#[cfg(within_an_option)]
fn elided(set: Option<ParamSet<Query<&str>>>) -> usize {
    set.map_or(0, |set| set.count())
}

fn main() {
    println!("{}", names(ParamSet(&mut vec!["a", "b"])));
    println!("{}", both(&mut ParamSet(&mut (vec!["a"], vec![(1, &2)]))));
    println!("{}", kept(ParamSet(&mut vec![]), "kept"));
    println!("{}", Systems(2).run(ParamSet(&mut vec![&1, &2, &3])));
    println!("{}", written(OtherSet(&mut vec!["c"])));
    #[cfg(local_name)]
    {
        let local = String::from("local");
        println!("{}", kept(ParamSet(&mut vec![]), &local));
    }
}
