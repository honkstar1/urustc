//! Edition 2015 reserves neither `async` nor `dyn`.

pub struct Job {
    pub dyn: u32,
}

pub fn async(job: &Job) -> u32 {
    job.dyn * 2
}

#[macro_export]
macro_rules! doubled {
    ($($value:expr),*) => {
        vec![$($crate::async(&$crate::Job { dyn: $value })),*]
    };
}
