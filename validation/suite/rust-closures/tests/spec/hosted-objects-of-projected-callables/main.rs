//! A parameter `impl Fn(&G) -> <G as Backend>::Texture` becomes an object
//! of the same signature, in which the associated type is already replaced.

trait Backend {
    type Texture;
    type Size;
}

struct Screen {
    width: u32,
}

impl Backend for Screen {
    type Texture = Vec<u32>;
    type Size = u32;
}

type Texture = <Screen as Backend>::Texture;
type Import = dyn Fn(&Screen, <Screen as Backend>::Size) -> Option<Texture>;

struct Pass {
    import: Box<Import>,
    release: Box<dyn FnMut(Texture) -> usize>,
}

impl Pass {
    fn new(
        import: impl Fn(&Screen, <Screen as Backend>::Size) -> Option<Texture> + 'static,
        release: impl FnMut(Texture) -> usize + 'static,
    ) -> Self {
        Self {
            import: Box::new(import),
            release: Box::new(release),
        }
    }

    fn run(&mut self, screen: &Screen, rows: u32) -> usize {
        match (self.import)(screen, rows) {
            Some(texture) => (self.release)(texture),
            None => 0,
        }
    }
}

/// The bound may also name the type that the projection is.
fn boxed<F>(make: F) -> Box<dyn Fn() -> Texture>
where
    F: Fn() -> Vec<u32> + 'static,
{
    Box::new(make)
}

/// `Size` is `u32`, and no other number.
#[cfg(other_result)]
fn wrong(size: impl Fn() -> <Screen as Backend>::Size + 'static) -> Box<dyn Fn() -> u64> {
    Box::new(size)
}

fn main() {
    let mut total = 0;
    let mut pass = Pass::new(
        |screen, rows| (rows > 0).then(|| vec![7; (screen.width * rows) as usize]),
        move |texture| {
            total += texture.len();
            total
        },
    );
    let screen = Screen { width: 3 };
    println!("{} {}", pass.run(&screen, 2), pass.run(&screen, 1));
    println!("{} {:?}", pass.run(&screen, 0), boxed(|| vec![1, 2])());
}
