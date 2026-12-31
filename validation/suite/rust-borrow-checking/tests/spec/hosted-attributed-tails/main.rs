//! An attribute on the block that ends a function changes nothing about its
//! value: the tail inside is where it is coerced. There `self.bytes`, an
//! `&mut [u8]` behind `&self`, is reborrowed as shared.

struct Buffer<'a> {
    bytes: &'a mut [u8],
}

impl Buffer<'_> {
    fn bytes(&self) -> &[u8] {
        #[cfg(not(other))]
        {
            self.bytes
        }
        #[cfg(other)]
        {
            &[]
        }
    }

    /// Blocks, branches and groups inside one another.
    fn part(&self, whole: bool) -> &[u8] {
        #[allow(unused_parens, unused_braces)]
        {
            if whole {
                #[cfg(not(other))]
                {
                    ({ self.bytes })
                }
            } else {
                &self.bytes[1..]
            }
        }
    }

    /// The one that is borrowed mutably is usable again after the block.
    fn first(&mut self) -> u8 {
        let first: &mut u8 = {
            let bytes: &mut [u8] = {
                #[cfg(not(other))]
                {
                    self.bytes
                }
            };
            bytes[0] += 1;
            &mut self.bytes[0]
        };
        *first
    }

    #[cfg(shared_source)]
    fn bytes_mut(&self) -> &mut [u8] {
        #[cfg(not(other))]
        {
            self.bytes
        }
    }

    /// Without a type to coerce to, the value is moved.
    #[cfg(moved_by_value)]
    fn moved(&self) -> usize {
        let bytes = {
            #[cfg(not(other))]
            {
                self.bytes
            }
        };
        bytes.len()
    }
}

/// An array becomes a slice there too.
fn slice(all: &[u16; 2]) -> &[u16] {
    let slice: &[u16] = {
        #[cfg(not(other))]
        {
            all
        }
    };
    slice
}

fn main() {
    let mut bytes = [1, 2, 3];
    let mut buffer = Buffer { bytes: &mut bytes };
    println!("{} {:?}", buffer.first(), buffer.bytes());
    println!("{:?} {:?}", buffer.part(true), buffer.part(false));
    println!("{:?}", slice(&[4, 5]));
}
