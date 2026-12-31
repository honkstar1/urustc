//! A function given for a parameter `F` takes its lifetimes from the input
//! that `F` is called with. Those of an object type, `dyn Shape<'v> + 'w`,
//! are among them.

trait Shape<'v> {
    fn name(&self) -> &'v str;
}

struct Named<'v>(&'v str);

impl<'v> Shape<'v> for Named<'v> {
    fn name(&self) -> &'v str {
        self.0
    }
}

fn apply<A, R>(input: A, f: impl FnOnce(A) -> R) -> R {
    f(input)
}

fn same<'v, 'w>(shape: Box<dyn Shape<'v> + 'w>) -> Box<dyn Shape<'v> + 'w> {
    shape
}

fn name<'v, 'w>(shape: Box<dyn Shape<'v> + 'w>) -> &'v str {
    shape.name()
}

/// Here `'w` is the caller's, and only `'x` is the call's.
fn visit<'w>(
    show: impl for<'x> Fn(&'x (dyn Shape<'w> + 'w)) -> &'x str,
    shape: &Named<'w>,
) -> String {
    show(shape).to_string()
}

fn shorter<'x, 'v>(shape: &'x (dyn Shape<'v> + 'v)) -> &'x str {
    &shape.name()[1..]
}

fn main() {
    let text = String::from("circle");
    println!(
        "{}",
        apply(Box::new(Named(&text)) as Box<dyn Shape<'_> + '_>, same).name()
    );

    // The name outlives the box, which is gone after the call.
    let kept = {
        let shape = Box::new(Named(&text)) as Box<dyn Shape<'_> + '_>;
        apply(shape, name)
    };
    println!("{kept}");
    println!("{}", visit(shorter, &Named(&text)));

    #[cfg(dropped)]
    {
        let kept = {
            let text = String::from("square");
            apply(Box::new(Named(&text)) as Box<dyn Shape<'_> + '_>, same)
        };
        println!("{}", kept.name());
    }
    #[cfg(changed)]
    {
        let mut text = text;
        let kept = apply(Box::new(Named(&text)) as Box<dyn Shape<'_> + '_>, name);
        text.push('s');
        println!("{kept}");
    }
}
