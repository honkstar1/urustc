//! `AsArray<D>` needs `D: 'static`, so `T::Sql` is a type only where that
//! holds. A function whose signature names `T::Sql` may rely on it without a
//! clause of its own.

use std::any::Any;

trait AsArray<D: 'static> {
    type Sql;
    fn sql(self) -> Self::Sql;
}

struct Postgres(u8);

impl AsArray<Postgres> for &[u8] {
    type Sql = String;
    fn sql(self) -> String {
        format!("{self:?}")
    }
}

impl<D: 'static> AsArray<D> for u8 {
    type Sql = u8;
    fn sql(self) -> u8 {
        self
    }
}

struct Among<E>(E);

/// The result names `T::Sql`.
fn among<D, T>(values: T) -> Among<T::Sql>
where
    T: AsArray<D>,
{
    Among(values.sql())
}

/// So does the input. The box needs `D: 'static`.
fn keep<D, T: AsArray<D>>(backend: D, _: &Among<T::Sql>) -> Box<dyn Any> {
    Box::new(backend)
}

/// A type inside a callable's signature counts too.
fn show<D, T: AsArray<D>>(backend: D, values: T, show: &dyn Fn(T::Sql)) -> Box<dyn Any> {
    show(values.sql());
    Box::new(backend)
}

#[cfg(no_member)]
fn unnamed<D, T: AsArray<D>>(_: T) {}

/// The equality says what `T::Sql` is. `String` implies nothing of `D`.
#[cfg(known_member)]
fn known<D, T: AsArray<D, Sql = String>>(_: T::Sql) {}

#[cfg(borrowed)]
fn borrowed(backend: &u8) -> Box<dyn Any> {
    keep::<&u8, u8>(backend, &Among(1))
}

fn main() {
    let values: &[u8] = &[3, 5];
    let any = among(values);
    println!("= ANY({})", any.0);
    let kept = keep::<Postgres, &[u8]>(Postgres(16), &any);
    println!("version {}", kept.downcast_ref::<Postgres>().unwrap().0);
    let kept = show(Postgres(17), values, &|sql| println!("<> ALL({sql})"));
    println!("version {}", kept.downcast_ref::<Postgres>().unwrap().0);
    println!("{}", keep::<u16, u8>(18, &Among(1)).is::<u16>());
}
