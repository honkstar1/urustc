//! An implementation's signature can name a projection that an implementation
//! below decides, or the one being checked at other arguments. Compare it
//! with the trait's once every implementation is known.

struct Tcp;

trait Connection {
    type Buffer;
    fn read(&self, size: usize) -> Option<Self::Buffer>;
}

/// The buffer of `Stream<Tcp>`.
type Buffer = <Stream as Connection>::Buffer;

struct Stream<Socket = Tcp>(Socket);

impl<Socket> Connection for Stream<Socket> {
    type Buffer = Vec<u8>;

    /// It is the one of every stream.
    fn read(&self, size: usize) -> Option<Buffer> {
        Some(vec![size as u8; size])
    }
}

#[derive(Debug)]
struct Player(u8);

enum Side {
    Left,
    Right,
}

trait At<Key> {
    type Value;
    fn at(&self, key: Key) -> &Self::Value;
}

trait AtMut<Key>: At<Key> {
    fn at_mut(&mut self, key: Key) -> &mut Self::Value;
}

/// An array has the keys of its slice, and `Side` may be one of them until
/// the implementations for slices are known.
impl<T, Key, const N: usize> At<Key> for [T; N]
where
    [T]: At<Key>,
{
    type Value = <[T] as At<Key>>::Value;

    fn at(&self, key: Key) -> &Self::Value {
        self.as_slice().at(key)
    }
}

impl AtMut<Side> for [Player; 2] {
    fn at_mut(&mut self, side: Side) -> &mut Player {
        &mut self[side as usize]
    }
}

impl At<Side> for [Player; 2] {
    type Value = Player;

    fn at(&self, side: Side) -> &Player {
        &self[side as usize]
    }
}

impl<T, Key: Position> At<Key> for [T] {
    type Value = T;

    fn at(&self, key: Key) -> &T {
        &self[key.position()]
    }
}

trait Position {
    fn position(self) -> usize;
}

impl Position for usize {
    fn position(self) -> usize {
        self
    }
}

#[cfg(one_socket)]
mod wrong {
    use super::{Connection, Tcp};

    struct Held<Socket>(Socket);

    impl<Socket> Connection for Held<Socket> {
        type Buffer = Socket;

        fn read(&self, _: usize) -> Option<<Held<Tcp> as Connection>::Buffer> {
            Some(Tcp)
        }
    }
}

#[cfg(other_value)]
impl AtMut<usize> for [Player; 2] {
    fn at_mut(&mut self, _: usize) -> &mut u8 {
        &mut self[0].0
    }
}

fn main() {
    println!("{:?} {:?}", Stream(Tcp).read(2), Stream("file").read(1));

    let mut players = [Player(1), Player(2)];
    players.at_mut(Side::Right).0 += 5;
    println!("{:?} {:?}", players.at(Side::Left), players.at(Side::Right));
    println!("{:?}", players.at(1));
}
