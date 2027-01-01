//! `fn(_) -> _` takes its types from the function, with the lifetimes that the
//! signature connects, also as a field of a tuple or an element of an array.
fn first(text: &String) -> &str {
    text.split(' ').next().unwrap_or("")
}
fn last(text: &String) -> &str {
    text.split(' ').next_back().unwrap_or("")
}
fn left<'a>(left: &'a str, _: &str) -> &'a str {
    left
}

fn pair() {
    let pair: (fn(_) -> _, u8) = (first, 1);
    let text = String::from("one two");
    // The result borrows the input.
    let word = pair.0(&text);
    println!("{} {}", word, pair.1);

    #[cfg(tuple)]
    {
        let word;
        {
            let short = String::from("short lived");
            word = pair.0(&short);
        }
        println!("{word}");
    }
}

fn list() {
    let list: [(&str, fn(_) -> _); 2] = [("first", first), ("last", last)];
    let text = String::from("three four five");
    for (name, function) in list {
        println!("{name} {}", function(&text));
    }

    #[cfg(array)]
    {
        let word;
        {
            let short = String::from("short lived");
            word = list[1].1(&short);
        }
        println!("{word}");
    }
}

/// The second input has a lifetime of its own, which the result doesn't name.
fn independent() {
    let long = String::from("long");
    let result;
    let pointers: (fn(_, _) -> _, u8) = (left, 2);
    {
        let short = String::from("short");
        result = pointers.0(&long, &short);
    }
    println!("{result}");
}

fn main() {
    pair();
    list();
    independent();
}
