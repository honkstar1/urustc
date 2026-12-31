//! A generic function calls `load` on an `Insert<Batch<V>>`. Two implementations
//! have that type. The blanket one asks the query of the insert, a
//! `Returning<Batch<V>>`, to run on the connection's database. For a `File` it
//! does not, whatever `V` is, so the other one is called.

use std::fmt::Display;

struct Small;
struct Large;

trait Connection {
    type Database;
}

struct File;
struct Server;

impl Connection for File {
    type Database = Small;
}

impl Connection for Server {
    type Database = Large;
}

trait Values<D> {
    fn list(&self) -> String;
}

struct One<V>(V);
struct Batch<V>(Vec<V>);

impl<V: Display, D> Values<D> for One<V> {
    fn list(&self) -> String {
        format!("({})", self.0)
    }
}

impl<V: Display> Values<Large> for Batch<V> {
    fn list(&self) -> String {
        self.0.iter().map(|value| format!("({value})")).collect()
    }
}

trait AsQuery {
    type Query;
    fn query(self) -> Self::Query;
}

struct Insert<V>(V);
struct Returning<V>(V);

impl<V> AsQuery for Insert<V> {
    type Query = Returning<V>;

    fn query(self) -> Returning<V> {
        Returning(self.0)
    }
}

trait Runs<D> {
    fn run(&self) -> String;
}

impl<V: Values<D>, D> Runs<D> for Returning<V> {
    fn run(&self) -> String {
        format!("insert {}", self.0.list())
    }
}

trait Load<C> {
    fn load(self, connection: &C) -> String;
}

impl<C, D, T> Load<C> for T
where
    C: Connection<Database = D>,
    T: AsQuery,
    T::Query: Runs<D>,
{
    fn load(self, _: &C) -> String {
        self.query().run()
    }
}

/// A small database takes one value at a time.
impl<V: Display> Load<File> for Insert<Batch<V>> {
    fn load(self, connection: &File) -> String {
        let loads = self
            .0
            .0
            .into_iter()
            .map(|value| Insert(One(value)).load(connection));
        loads.collect::<Vec<_>>().join("; ")
    }
}

fn store<V: Display>(values: Vec<V>, file: &File) -> String {
    Insert(Batch(values)).load(file)
}

fn store_at_once<V: Display>(values: Vec<V>, server: &Server) -> String {
    Insert(Batch(values)).load(server)
}

fn store_any<V: Values<Small>>(values: V, file: &File) -> String {
    Insert(values).load(file)
}

#[cfg(both_apply)]
fn store_either<V: Display>(values: Vec<V>, file: &File) -> String
where
    Batch<V>: Values<Small>,
{
    Insert(Batch(values)).load(file)
}

#[cfg(no_clause)]
fn store_unknown<V>(values: V, file: &File) -> String {
    Insert(values).load(file)
}

fn main() {
    println!("{}", store(vec![1, 2], &File));
    println!("{}", store_at_once(vec![1, 2], &Server));
    println!("{}", store_any(One("three"), &File));
}
