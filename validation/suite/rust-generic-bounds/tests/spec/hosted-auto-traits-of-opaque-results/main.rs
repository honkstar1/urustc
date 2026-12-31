//! `impl Job` is `Send` if `Job` has the supertrait `Send`, also in a caller
//! that knows no more than the trait. `impl Iterator<Item: Send>` says that the
//! items are. The iterator itself may still hold an `Rc`.

use std::rc::Rc;
use std::sync::Arc;

fn name_sendable<T: Send>(_: &T) -> &'static str {
    "send"
}

trait Task: Send {
    fn run(&self) -> String;
}

trait Job: Task {}

impl<F: Fn() -> String + Send> Task for F {
    fn run(&self) -> String {
        self()
    }
}

impl<F: Fn() -> String + Send> Job for F {}

trait Planner {
    /// Every planner has to give a job that is `Send`.
    fn plan(&self, name: &str) -> impl Job;

    /// Only the items have to be.
    fn hours(&self) -> impl Iterator<Item: Send + Into<u32>>;
}

struct Shared(Arc<str>);

impl Planner for Shared {
    fn plan(&self, name: &str) -> impl Job {
        let text = format!("{name} by {}", self.0);
        move || text.clone()
    }

    fn hours(&self) -> impl Iterator<Item: Send + Into<u32>> {
        let step = Rc::new(2u8);
        (1..4u8).map(move |hour| hour * *step)
    }
}

struct Wrapped<T>(T, &'static str);

fn plan_all<P: Planner>(planner: &P) -> Vec<String> {
    let first = planner.plan("first");
    let wrapped = Wrapped(planner.plan("second"), "wrapped");
    let listed = [Some(planner.plan("third"))];
    println!("{} {}", name_sendable(&wrapped), name_sendable(&listed));
    let [third] = listed;
    let third = third.map_or(String::new(), |job| job.run());
    vec![
        first.run(),
        format!("{} {}", wrapped.0.run(), wrapped.1),
        third,
    ]
}

fn all_hours<P: Planner>(planner: &P) -> u32 {
    let mut sum = 0;
    for hour in planner.hours() {
        name_sendable(&hour);
        sum += hour.into();
    }
    #[cfg(declared)]
    name_sendable(&planner.hours());
    #[cfg(wrapped)]
    name_sendable(&Wrapped(planner.hours(), "wrapped"));
    sum
}

fn counter() -> impl Iterator<Item: Send> {
    let count = Rc::new(3);
    std::iter::repeat_n(1u8, 2).map(move |n| n + *count)
}

fn main() {
    let planner = Shared("me".into());
    println!("{:?}", plan_all(&planner));
    println!("{}", all_hours(&planner));
    println!("{}", counter().count());
    #[cfg(hidden)]
    name_sendable(&counter());
}
