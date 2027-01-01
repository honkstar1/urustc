//! Two blanket impls do not overlap if the only impl that one's bound can
//! have gives a type that does not meet the other's.

struct Point<N>(N, N);
struct Line<N>(Point<N>, Point<N>);

/// A whole set of points.
trait Points {
    fn points(&self) -> usize;
}

/// The only one for a slice: of points.
impl<N> Points for &[Point<N>] {
    fn points(&self) -> usize {
        self.len()
    }
}

impl<N> Points for Line<N> {
    fn points(&self) -> usize {
        2
    }
}

/// One of several lines.
trait Stretch {
    type Number;
    fn ends(&self) -> [&Self::Number; 4];
}

impl<N> Stretch for Line<N> {
    type Number = N;
    fn ends(&self) -> [&N; 4] {
        [&self.0.0, &self.0.1, &self.1.0, &self.1.1]
    }
}

#[cfg(points_stretch)]
impl<N> Stretch for Point<N> {
    type Number = N;
    fn ends(&self) -> [&N; 4] {
        [&self.0, &self.1, &self.0, &self.1]
    }
}

/// A second impl for slices, so that lines can meet both bounds.
#[cfg(points_of_lines)]
impl Points for &[Line<u8>] {
    fn points(&self) -> usize {
        2 * self.len()
    }
}

trait Describe {
    fn describe(&self) -> String;
}

/// `&[S]: Points` leaves only `S = Point<N>`, which is no `Stretch`.
impl<P: Points> Describe for P {
    fn describe(&self) -> String {
        format!("{} points", self.points())
    }
}

impl<S: Stretch> Describe for &[S]
where
    S::Number: ToString,
{
    fn describe(&self) -> String {
        let ends = self.iter().flat_map(|s| s.ends());
        let ends: Vec<_> = ends.map(|n| n.to_string()).collect();
        format!("{} lines {}", self.len(), ends.join(","))
    }
}

/// Types of one struct are told apart, too.
trait Narrow {}
trait Wide {}
impl Narrow for Point<u8> {}
impl Wide for &[Point<u32>] {}

trait Width {
    fn width(&self) -> usize;
}

impl<T: Wide> Width for T {
    fn width(&self) -> usize {
        32
    }
}

impl<T: Narrow> Width for &[T] {
    fn width(&self) -> usize {
        8 * self.len()
    }
}

fn main() {
    let points = [Point(1, 2), Point(3, 4), Point(5, 6)];
    println!("{}", (&points[..]).describe());
    let line = Line(Point('a', 'b'), Point('c', 'd'));
    println!("{}", line.describe());
    println!("{}", (&[line][..]).describe());
    let (wide, narrow) = ([Point(1u32, 2)], [Point(1u8, 2), Point(3, 4)]);
    println!("{} {}", (&wide[..]).width(), (&narrow[..]).width());
}
