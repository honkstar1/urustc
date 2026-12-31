//! A closure may be boxed for `dyn Update<_>` while the argument is open, if
//! the trait `Update<V>` has the supertrait `Fn(V) -> Vec<V>`. That supertrait
//! gives the closure its parameter, whose methods the body then finds.

trait Update<V>: Fn(V) -> Vec<V> {}

impl<V, F: Fn(V) -> Vec<V>> Update<V> for F {}

trait Measure<V>: Fn(&V) -> usize {}

impl<V, F: Fn(&V) -> usize> Measure<V> for F {}

/// Callable by the supertrait of its supertrait.
trait Lists<V>: Step<Vec<V>> {}

trait Step<V>: FnMut(V) -> V {}

impl<V, F: FnMut(V) -> V> Step<V> for F {}

impl<V, F: Step<Vec<V>>> Lists<V> for F {}

trait Value: Copy {
    fn truthy(&self) -> bool;
}

impl Value for u8 {
    fn truthy(&self) -> bool {
        *self != 0
    }
}

fn update<V>(value: V, by: Box<dyn Update<V> + '_>) -> Vec<V> {
    by(value)
}

fn measure<V>(value: V, by: &dyn Measure<V>) -> usize {
    by(&value)
}

fn repeat<V>(list: Vec<V>, mut by: Box<dyn Lists<V>>) -> Vec<V> {
    let list = by(list);
    by(list)
}

fn kept<V: Value>(value: V, times: usize) -> Vec<V> {
    update(
        value,
        Box::new(|v| if v.truthy() { vec![v; times] } else { vec![] }),
    )
}

#[cfg(no_impl)]
fn wrong() {
    trait Named<V>: Fn(V) -> V {
        fn name(&self) -> String;
    }
    fn named<V>(value: V, by: Box<dyn Named<V>>) -> V {
        by(value)
    }
    named(1u8, Box::new(|v| v));
}

fn main() {
    println!("{:?} {:?}", kept(7u8, 3), kept(0u8, 3));
    println!("{}", measure("text".to_string(), &|s| s.len()));
    println!("{}", measure(7u8, &|n| n.count_ones() as usize));
    let mut calls = 0;
    let list = repeat(
        vec!['a', 'b', 'c'],
        Box::new(move |mut list| {
            calls += 1;
            list.rotate_left(1);
            list.truncate(4 - calls);
            list
        }),
    );
    println!("{list:?}");
    #[cfg(result)]
    update("text".to_string(), Box::new(|s| s.len()));
}
