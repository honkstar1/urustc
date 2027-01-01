//! An absent column is text, or a row of up to sixteen columns of its own.
//! Which one is asked for is not known at first, so each column of `Person`
//! tries all of them, and each row asks two things about the rest of it, which
//! ask the same two again. None of it is decided until the kinds are.

struct Text;
struct Absent<K>(K);

trait Kind {
    fn names() -> String;
}
trait Width {
    const WIDTH: usize;
}
impl Kind for Text {
    fn names() -> String {
        "t".to_string()
    }
}
impl Width for Text {
    const WIDTH: usize = 1;
}
impl<K: Kind> Kind for Absent<K> {
    fn names() -> String {
        K::names() + "?"
    }
}
impl<K: Width> Width for Absent<K> {
    const WIDTH: usize = K::WIDTH;
}
impl Kind for () {
    fn names() -> String {
        String::new()
    }
}
impl Width for () {
    const WIDTH: usize = 0;
}

trait Read<K> {
    fn read(next: &mut u32) -> Self;
}
impl Read<Text> for String {
    fn read(next: &mut u32) -> String {
        *next += 1;
        format!("text {next}")
    }
}
impl Read<Absent<Text>> for Option<String> {
    fn read(next: &mut u32) -> Option<String> {
        let text = <String as Read<Text>>::read(next);
        (*next % 2 == 1).then_some(text)
    }
}

macro_rules! rows {
    () => {};
    ($t:ident $k:ident $(, $ts:ident $ks:ident)*) => {
        impl<$k: Kind, $($ks),*> Kind for ($k, $($ks,)*)
        where
            ($($ks,)*): Kind + Width,
        {
            fn names() -> String {
                $k::names() + &<($($ks,)*)>::names()
            }
        }
        impl<$k: Width, $($ks),*> Width for ($k, $($ks,)*)
        where
            ($($ks,)*): Kind + Width,
        {
            const WIDTH: usize = $k::WIDTH + <($($ks,)*)>::WIDTH;
        }
        impl<$t: Read<$k>, $($ts: Read<$ks>,)* $k, $($ks),*>
            Read<($k, $($ks,)*)> for ($t, $($ts,)*)
        {
            fn read(next: &mut u32) -> Self {
                ($t::read(next), $($ts::read(next),)*)
            }
        }
        impl<Row, $k, $($ks),*> Read<Absent<($k, $($ks,)*)>> for Option<Row>
        where
            ($k, $($ks,)*): Kind,
            Row: Read<($k, $($ks,)*)>,
        {
            fn read(next: &mut u32) -> Option<Row> {
                Some(Row::read(next))
            }
        }
        rows!($($ts $ks),*);
    };
}
rows!(
    A Ka, B Kb, C Kc, D Kd, E Ke, F Kf, G Kg, H Kh,
    I Ki, J Kj, K Kk, L Kl, M Km, N Kn, O Ko, P Kp
);

type Name = Option<String>;
type Person = (
    Name,
    Name,
    Option<(String, Name)>,
    Name,
    Name,
    Name,
    Name,
    Name,
);
type PersonKind = (
    Absent<Text>,
    Absent<Text>,
    Absent<(Text, Absent<Text>)>,
    Absent<Text>,
    Absent<Text>,
    Absent<Text>,
    Absent<Text>,
    Absent<Text>,
);

fn load<Row: Read<K>, K>(_: &Option<K>) -> Row {
    Row::read(&mut 0)
}

fn about<K: Kind + Width>(_: Option<K>) -> (String, usize) {
    (K::names(), K::WIDTH)
}

fn main() {
    let mut kind = None;
    println!("{:?}", load::<Person, _>(&kind));
    #[cfg(not(wrong_kind))]
    {
        kind = None::<PersonKind>;
    }
    #[cfg(wrong_kind)]
    {
        // The third column is a row.
        type Name = Absent<Text>;
        kind = None::<(Name, Name, Name, Name, Name, Name, Name, Name)>;
    }
    println!("{:?}", about(kind));
}
