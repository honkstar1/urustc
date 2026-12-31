//! `<u32 as Rule>::Form` stands for `fn(&str) -> &str`. By whatever alias you
//! name it, each call still chooses its own lifetime: the normal form of an
//! associated type includes the lifetimes that the type binds.

trait Rule {
    type Form;
}

impl Rule for u8 {
    type Form = Box<dyn Fn(&str) -> usize>;
}

impl Rule for u16 {
    type Form = Option<Box<dyn for<'a> Fn(&'a str) -> &'a str>>;
}

impl Rule for u32 {
    type Form = fn(&str) -> &str;
}

type Form<T> = <T as Rule>::Form;
type Plain = <u32 as Rule>::Form;

fn first(text: &str) -> &str {
    text.split(' ').next().unwrap_or(text)
}

struct Kept {
    form: Form<u8>,
}

fn lengths(text: &str) -> Vec<usize> {
    let given: Box<dyn Fn(&str) -> usize> = Box::new(|t| t.len());
    let form: Form<u8> = given;
    let later: Form<u8>;
    later = Box::new(|t| t.trim().len());
    let (paired, n): (Form<u8>, usize) = (Box::new(|_| 1), 5);
    let mut kept = Kept {
        form: Box::new(|_| 0),
    };
    kept.form = Box::new(move |t| t.len() * n);
    let listed: Vec<Form<u8>> = vec![form, later, paired, kept.form];
    listed.iter().map(|form| form(text)).collect()
}

fn firsts(text: &str) -> String {
    let plain: Plain = first;
    let written: Form<u32> = |t| t.trim();
    let optional: Form<u16> = Some(Box::new(|t| &t[1..]));
    let own = text.to_uppercase();
    // `own` ends before `text`: two lifetimes for one `plain`.
    let upper = plain(&own).to_string();
    let rest = optional.map_or("", |form| form(text));
    format!("{} {upper} {} {rest:?}", plain(text), written(text))
}

#[cfg(one_lifetime)]
fn wrong(only: fn(&'static str) -> &'static str, text: &str) {
    let form: Form<u32> = only;
    form(text);
}

#[cfg(result_lives_on)]
fn wrong(form: Form<u32>) -> &'static str {
    let own = String::from("own");
    form(&own)
}

fn main() {
    println!("{:?}", lengths(" ab "));
    println!("{}", firsts("one two"));
}
