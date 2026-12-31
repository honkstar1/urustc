//! `J: Hire<Copier>` may only be written where `Copier: Worker<J>` holds, which
//! needs `J: Clone`. A clause beside it says that, for a method also about the
//! parameter of its impl. All clauses of an item hold while each is checked.

use std::fmt::Debug;

trait Worker<J> {
    fn work(&self, job: &J) -> String;
}

trait Hire<W: Worker<Self>>: Sized {
    fn hire(&self, worker: &W) -> String {
        format!("<{}>", worker.work(self))
    }
}

/// Works on a copy of the job.
struct Copier;

impl<J: Clone + Debug> Worker<J> for Copier {
    fn work(&self, job: &J) -> String {
        let (copy, again) = (job.clone(), job.clone());
        format!("{copy:?} {again:?}")
    }
}

/// Takes the job as it is, which only a `Copy` one allows.
struct Taker;

impl<J: Copy + Debug> Worker<J> for Taker {
    fn work(&self, job: &J) -> String {
        let taken = *job;
        format!("{taken:?}")
    }
}

impl<W: Worker<String>> Hire<W> for String {}
impl<W: Worker<u8>> Hire<W> for u8 {}
impl<W: Worker<[u8; 2]>> Hire<W> for [u8; 2] {}

struct Queue<J>(Vec<J>);

impl<J> Queue<J> {
    fn copied(&self) -> Vec<String>
    where
        J: Clone + Debug,
        J: Hire<Copier>,
    {
        self.0.iter().map(|job| job.hire(&Copier)).collect()
    }

    /// `Copy` has the supertrait `Clone`.
    fn either(&self) -> Vec<String>
    where
        J: Hire<Copier> + Hire<Taker> + Copy + Debug,
    {
        let hire = |job: &J| job.hire(&Copier) + &job.hire(&Taker);
        self.0.iter().map(hire).collect()
    }

    /// `[J; 2]` is `Clone` because `J` is.
    fn paired(&self) -> String
    where
        J: Copy + Debug,
        [J; 2]: Hire<Copier>,
    {
        [self.0[0], self.0[1]].hire(&Copier)
    }

    #[cfg(no_clause)]
    fn wrong(&self) -> String
    where
        J: Debug,
        J: Hire<Copier>,
    {
        self.0[0].hire(&Copier)
    }

    #[cfg(weaker_clause)]
    fn wrong(&self) -> String
    where
        J: Clone + Debug,
        J: Hire<Taker>,
    {
        self.0[0].hire(&Taker)
    }
}

trait Job {
    fn hired(&self) -> String
    where
        Self: Clone + Debug + Sized,
        Self: Hire<Copier>,
    {
        self.hire(&Copier)
    }
}

impl Job for String {}

fn main() {
    println!(
        "{:?}",
        Queue(vec!["a".to_string(), "b".to_string()]).copied()
    );
    let numbers = Queue(vec![1u8, 2]);
    println!("{:?} {}", numbers.either(), numbers.paired());
    println!("{}", "c".to_string().hired());
}
