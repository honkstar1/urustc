//! The trait promises that the iterator of `checked` can be sent to another
//! thread. An implementation whose iterator holds a `&K::Key` keeps this if
//! `K::Key` may be shared, which a bound in the trait `Keys` says.

trait Key: Sync + Clone {
    fn code(&self) -> u8;
}

trait Check {
    type Key: Sync;
    fn checked(&self, key: &Self::Key, text: &[u8]) -> impl Iterator<Item = u8> + Send;
}

/// What `Key` requires holds for `Self::Key` too.
trait Keys {
    type Key: Key;
    fn turned(&self, code: u8) -> u8;
}

/// The bytes of a text, each changed by the key.
struct Changed<K, P, T> {
    keys: K,
    key: P,
    text: T,
}

impl<K: Keys> Iterator for Changed<&K, &K::Key, std::slice::Iter<'_, u8>> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        match self.text.next() {
            Some(byte) => Some(byte ^ self.keys.turned(self.key.code())),
            None => None,
        }
    }
}

struct Shifted<K>(K);

impl<K: Keys + Sync> Check for Shifted<K> {
    type Key = K::Key;

    fn checked(&self, key: &K::Key, text: &[u8]) -> impl Iterator<Item = u8> {
        let (keys, text) = (&self.0, text.iter());
        Changed { keys, key, text }
    }
}

#[cfg(owned_key)]
struct Owned<K>(K);

#[cfg(owned_key)]
impl<K: Key> Iterator for Owned<K> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        Some(self.0.code())
    }
}

/// An iterator that owns its key needs a key that can be sent.
#[cfg(owned_key)]
impl<K: Keys> Check for (K, u8) {
    type Key = K::Key;

    fn checked(&self, key: &K::Key, _: &[u8]) -> impl Iterator<Item = u8> {
        Owned(key.clone())
    }
}

/// Nothing says that `K` can be shared.
#[cfg(shared_state)]
impl<K: Keys> Check for [K; 1] {
    type Key = K::Key;

    fn checked(&self, key: &K::Key, text: &[u8]) -> impl Iterator<Item = u8> {
        let ([keys], text) = (self, text.iter());
        Changed { keys, key, text }
    }
}

#[derive(Clone)]
struct Small(u8);

impl Key for Small {
    fn code(&self) -> u8 {
        self.clone().0
    }
}

struct Turn(u32);

impl Keys for Turn {
    type Key = Small;

    fn turned(&self, code: u8) -> u8 {
        code.rotate_left(self.0)
    }
}

/// What `Check` promises holds for every implementation.
fn sent<C: Check>(check: &C, key: &C::Key, text: &[u8]) -> Vec<u8> {
    fn collect(bytes: impl Iterator<Item = u8> + Send) -> Vec<u8> {
        bytes.collect()
    }
    collect(check.checked(key, text))
}

fn main() {
    let check = Shifted(Turn(4));
    let hidden = sent(&check, &Small(0x21), b"text");
    println!("{hidden:?}");
    let text = sent(&check, &Small(0x21), &hidden);
    println!("{}", String::from_utf8_lossy(&text));
}
