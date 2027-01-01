//! The output of a Microsoft decorated name: source names and function
//! parameter types repeat as back-references, numbers use the digits `A`-`P`.

use super::microsoft_md5_h::digest;

/// Longer names are replaced by a hash of themselves.
const kNameLimit: usize = 4096;
/// Both back-reference tables hold ten entries, one for each digit.
const kBackReferences: usize = 10;

/// One back-reference context. A template instantiation name is written in a
/// context of its own ([`MsWriter::nested`]).
#[derive(Default)]
pub struct MsWriter {
    out: Vec<u8>,
    names: Vec<Vec<u8>>,
    // Parameter types: the type's identity and its form (decayed array).
    arguments: Vec<(usize, u8)>,
    /// Function names being written around this one.
    pub depth: u32,
}

impl MsWriter {
    pub fn nested(&self) -> Self {
        Self {
            depth: self.depth,
            ..Self::default()
        }
    }

    pub fn put(&mut self, bytes: &[u8]) {
        self.out.extend_from_slice(bytes);
    }

    pub fn byte(&mut self, byte: u8) {
        self.out.push(byte);
    }

    pub fn len(&self) -> usize {
        self.out.len()
    }

    pub fn is_empty(&self) -> bool {
        self.out.is_empty()
    }

    fn back_reference(&mut self, index: usize) {
        self.out.push(b'0' + index as u8);
    }

    /// An identifier and its `@`, or the digit of an earlier occurrence.
    pub fn source_name(&mut self, name: &[u8]) {
        if let Some(index) = self.names.iter().position(|known| known == name) {
            return self.back_reference(index);
        }
        self.out.extend_from_slice(name);
        self.out.push(b'@');
        if self.names.len() < kBackReferences {
            self.names.push(name.to_vec());
        }
    }

    /// The name of a class or variable template specialization, written in
    /// `inner`: it is one name of this context.
    pub fn template_name(&mut self, inner: Self) {
        self.source_name(&inner.out);
    }

    /// The bytes of a context, to be written as one name of another.
    pub fn into_bytes(self) -> Vec<u8> {
        self.out
    }

    /// The name of a function template specialization, which is never a
    /// back-reference.
    pub fn function_template_name(&mut self, inner: Self) {
        self.out.extend_from_slice(&inner.out);
        self.out.push(b'@');
    }

    /// A number: 1 to 10 as one digit, else hexadecimal in `A`-`P` with `@`.
    pub fn number(&mut self, value: i64) {
        if value < 0 {
            self.out.push(b'?');
        }
        let magnitude = value.unsigned_abs();
        if (1..=10).contains(&magnitude) {
            self.out.push(b'0' + (magnitude - 1) as u8);
            return;
        }
        self.hexadecimal(magnitude);
    }

    /// The digits `A`-`P` of a number and `@`.
    pub fn hexadecimal(&mut self, mut magnitude: u64) {
        let mut digits = [0u8; 16];
        let mut start = digits.len();
        loop {
            start -= 1;
            digits[start] = b'A' + (magnitude & 15) as u8;
            magnitude >>= 4;
            if magnitude == 0 {
                break;
            }
        }
        self.out.extend_from_slice(&digits[start..]);
        self.out.push(b'@');
    }

    /// Writes the back-reference of a parameter type seen before.
    pub fn repeated_argument(&mut self, key: (usize, u8)) -> bool {
        match self.arguments.iter().position(|&known| known == key) {
            Some(index) => {
                self.back_reference(index);
                true
            }
            None => false,
        }
    }

    /// Enters a parameter type written from `start`; one-letter encodings are
    /// not worth a back-reference.
    pub fn argument_written(&mut self, key: (usize, u8), start: usize) {
        if self.out.len() - start > 1 && self.arguments.len() < kBackReferences {
            self.arguments.push(key);
        }
    }

    pub fn finish(self) -> Vec<u8> {
        if self.out.len() <= kNameLimit {
            return self.out;
        }
        let mut hashed = b"??@".to_vec();
        for byte in digest(&self.out) {
            hashed.extend_from_slice(format!("{byte:02x}").as_bytes());
        }
        hashed.push(b'@');
        hashed
    }
}
