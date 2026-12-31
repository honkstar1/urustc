//! `store` takes a `&mut P::Store<S>` and an `S`. The store of the caller is
//! a `P::Store<&Key>`, so `S` is `&Key` before the second argument is seen:
//! that may be a `&mut Key`, which becomes a `&Key`.

struct Key {
    name: &'static str,
    uses: u32,
}

trait Place {
    type Store<S>;
    fn store<S>(&mut self, store: &mut Self::Store<S>, item: S);
}

/// Keeps every item.
struct All;

impl Place for All {
    type Store<S> = Vec<S>;

    fn store<S>(&mut self, store: &mut Vec<S>, item: S) {
        store.push(item);
    }
}

/// Keeps the last item, and counts.
struct Last(u32);

impl Place for Last {
    type Store<S> = Option<S>;

    fn store<S>(&mut self, store: &mut Option<S>, item: S) {
        *store = Some(item);
        self.0 += 1;
    }
}

fn store<P: Place, S>(place: &mut P, store: &mut P::Store<S>, item: S) {
    place.store(store, item);
}

fn keep<'a, P: Place>(place: &mut P, kept: &mut P::Store<&'a Key>, key: &'a mut Key) {
    key.uses += 1;
    place.store(kept, key);
}

/// An array becomes a slice in the same way.
fn lines<'a, P: Place>(place: &mut P, kept: &mut P::Store<&'a [u8]>, line: &'a mut [u8; 3]) {
    line.reverse();
    store(place, kept, line);
}

/// Nothing makes a `&mut Key` of a `&Key`.
#[cfg(mutable_needed)]
fn wrong<'a, P: Place>(place: &mut P, kept: &mut P::Store<&'a mut Key>, key: &'a Key) {
    place.store(kept, key);
}

/// If the item comes first, it decides `S`.
#[cfg(own_first)]
fn wrong<'a, P: Place>(place: &mut P, kept: &mut P::Store<&'a Key>, key: &'a mut Key) {
    fn swapped<P: Place, S>(place: &mut P, item: S, store: &mut P::Store<S>) {
        place.store(store, item);
    }
    swapped(place, key, kept);
}

fn main() {
    let (mut first, mut second) = (Key { name: "a", uses: 0 }, Key { name: "b", uses: 4 });
    let mut kept = Vec::new();
    keep(&mut All, &mut kept, &mut first);
    keep(&mut All, &mut kept, &mut second);
    for key in kept {
        println!("{} {}", key.name, key.uses);
    }

    let (mut one, mut two) = ([1, 2, 3], [4, 5, 6]);
    let (mut last, mut line) = (Last(0), None);
    lines(&mut last, &mut line, &mut one);
    lines(&mut last, &mut line, &mut two);
    println!("{line:?} {}", last.0);
}
