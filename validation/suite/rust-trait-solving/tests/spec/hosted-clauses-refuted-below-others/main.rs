//! Two implementations are apart if a clause of one can't hold for the type of
//! the other. The reason may lie some implementations further down, or in a
//! parameter that would have to contain itself.

struct Json(u32);
struct Shape(u32);
struct Feature(u32);
struct Document(u32);

impl From<u32> for Shape {
    fn from(size: u32) -> Shape {
        Shape(size)
    }
}

impl<T: Into<Shape>> From<T> for Feature {
    fn from(shape: T) -> Feature {
        Feature(shape.into().0 + 1)
    }
}

impl<T: Into<Feature>> From<T> for Document {
    fn from(feature: T) -> Document {
        Document(feature.into().0 * 10)
    }
}

/// The library has `TryFrom<U> for T` where `U: Into<T>`. `Json: Into<Document>`
/// needs `Json: Into<Feature>`, and that `Json: Into<Shape>`.
impl TryFrom<Json> for Document {
    type Error = String;
    fn try_from(json: Json) -> Result<Document, String> {
        match json.0 {
            0 => Err("no document".to_string()),
            size => Ok(Document(size)),
        }
    }
}

#[cfg(holds)]
impl From<Json> for Shape {
    fn from(json: Json) -> Shape {
        Shape(json.0)
    }
}

struct Peek<I: Iterator>(I, Option<I::Item>);

impl<I: Iterator> Iterator for Peek<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        self.1.take().or_else(|| self.0.next())
    }
}

/// The library's `From<T> for T` would need a `Peek<I>` whose `IntoIter` is `I`.
/// But it is an iterator, so its `IntoIter` is `Peek<I>` itself.
impl<T: IntoIterator<IntoIter = I>, I: Iterator<Item = T::Item>> From<T> for Peek<I> {
    fn from(source: T) -> Self {
        let mut rest = source.into_iter();
        let first = rest.next();
        Peek(rest, first)
    }
}

trait Inner {
    type Of;
}

impl<T> Inner for Vec<T> {
    type Of = T;
}

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Inner<Of = U>, U> Describe for (T, U) {
    fn describe(&self) -> String {
        "a list and an element".to_string()
    }
}

/// No type is a `Vec` of itself.
impl<T> Describe for (Vec<T>, Vec<T>) {
    fn describe(&self) -> String {
        format!("{} and {}", self.0.len(), self.1.len())
    }
}

#[cfg(one_level)]
impl<T> Describe for (Vec<Option<T>>, Option<T>) {
    fn describe(&self) -> String {
        String::new()
    }
}

fn main() {
    println!("{}", Document::from(4).0);
    for size in [0, 7] {
        match Document::try_from(Json(size)) {
            Ok(document) => println!("{}", document.0),
            Err(error) => println!("{error}"),
        }
    }
    let peek: Peek<_> = vec![1, 2, 3].into();
    println!("{:?}", peek.1);
    println!("{}", peek.sum::<i32>());
    println!("{}", (vec![1], 2).describe());
    println!("{}", (vec![1], vec![2, 3]).describe());
}
