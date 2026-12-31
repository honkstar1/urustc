//! `trait Pick<T>: Fn(&T) -> &T` gives a closure its signature also while `T` is
//! open. The lifetimes in it are chosen by each call, whatever `T` becomes.

trait Pick<T>: Fn(&T) -> &T {}
impl<T, F: Fn(&T) -> &T> Pick<T> for F {}

trait Compare<T>: Fn(&T, &T) -> bool {}
impl<T, F: Fn(&T, &T) -> bool> Compare<T> for F {}

fn pick_each<T: Copy>(pick: &dyn Pick<T>, values: Vec<T>) -> Vec<T> {
    values.iter().map(|value| *pick(value)).collect()
}

fn best<T>(better: &dyn Compare<T>, values: Vec<T>) -> Option<T> {
    values
        .into_iter()
        .reduce(|best, next| match better(&next, &best) {
            true => next,
            false => best,
        })
}

fn main() {
    println!("{:?}", pick_each(&|value: &u8| value, vec![3u8, 4]));
    println!("{:?}", pick_each(&|value| value, vec!["five", "six"]));

    let count = std::cell::Cell::new(0);
    let better = best(
        &|next: &String, best: &String| {
            count.set(count.get() + 1);
            next.len() > best.len()
        },
        vec![String::from("one"), String::from("three")],
    );
    println!("{better:?} after {}", count.get());

    #[cfg(keeps_an_input)]
    {
        let zero = String::new();
        let kept = std::cell::Cell::new(&zero);
        best(
            &|next, _| {
                kept.set(next);
                true
            },
            vec![String::from("one"), String::from("freed by best")],
        );
        println!("{}", kept.get());
    }
}
