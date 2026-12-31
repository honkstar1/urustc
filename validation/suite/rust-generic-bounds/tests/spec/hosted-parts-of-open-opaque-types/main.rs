//! `impl IntoIterator<Item = T>` is used before `T` is known. Its bounds say
//! what its `IntoIter` is and yields, and the use of an item decides `T`.

use std::str::FromStr;

struct Input(&'static str);

struct Port(u16);

impl FromStr for Port {
    type Err = String;
    fn from_str(text: &str) -> Result<Port, String> {
        let number = text
            .trim()
            .parse()
            .map_err(|_| format!("no port: {text}"))?;
        Ok(Port(number))
    }
}

impl Input {
    fn arguments<T: FromStr<Err = String>>(&self) -> Result<impl IntoIterator<Item = T>, String> {
        self.0
            .split(',')
            .map(T::from_str)
            .collect::<Result<Vec<_>, _>>()
    }

    /// Each part with its name.
    fn named<'a, T: From<u8> + 'a>(&'a self) -> impl IntoIterator<Item = (&'a str, T)> {
        self.0.split(',').zip((1..).map(T::from))
    }
}

#[derive(Default)]
struct Server {
    sum: u32,
}

impl Server {
    fn listen(&mut self, port: Port) {
        self.sum += u32::from(port.0);
    }

    fn listen_to_all(&mut self, input: &Input) -> Result<u32, String> {
        for port in input.arguments()? {
            self.listen(port);
        }
        Ok(self.sum)
    }
}

fn numbers<T: From<u8>>(count: u8) -> impl IntoIterator<Item = T> {
    (1..=count).map(T::from)
}

fn show(at: usize, number: u64) {
    print!("{at}:{number} ");
}

fn main() {
    let mut server = Server::default();
    println!("{:?}", server.listen_to_all(&Input("80, 443")));
    println!("{:?}", server.listen_to_all(&Input("80,x")));

    for (name, number) in Input("a,b").named() {
        show(name.len(), number);
    }
    for (at, number) in numbers(2).into_iter().enumerate() {
        show(at, number);
    }
    numbers(1).into_iter().for_each(|number| show(9, number));
    println!();

    let mut rest = numbers(3).into_iter();
    let first: Option<i64> = rest.next();
    let all: Vec<_> = rest.chain(numbers(1)).collect();
    println!("{first:?} {all:?}");

    #[cfg(use_before)]
    for number in numbers(2) {
        println!("{}", number.count_ones());
        show(0, number);
    }
    #[cfg(no_bound)]
    for number in numbers(2).into_iter().rev() {
        show(0, number);
    }
}
