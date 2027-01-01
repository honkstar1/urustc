//! A closure that calls a field of an element, `(steps[i].run)(x)`, also
//! captures what the index uses.

struct Step<'a> {
    run: &'a dyn Fn(u32) -> u32,
    name: &'static str,
}

/// Where a job stands: in a list of indexes.
struct Cursor {
    order: [usize; 3],
    at: usize,
}

struct Job<'a> {
    cursor: &'a Cursor,
    own: Cursor,
}

fn all(call: &mut dyn FnMut(u32) -> u32) -> [u32; 2] {
    [call(1), call(2)]
}

fn advance(at: &mut usize) -> usize {
    *at += 1;
    *at
}

fn run(job: &Job<'_>, steps: &[Step<'_>]) -> [[u32; 2]; 4] {
    let first = job.cursor.order[0];
    [
        all(&mut |x| (steps[job.cursor.at].run)(x)),
        all(&mut |x| (steps[job.own.order[job.own.at]].run)(x)),
        all(&mut |x| (steps[first].run)(x)),
        // The index has an effect at each call.
        all(&mut {
            let mut at = 0;
            move |x| (steps[advance(&mut at)].run)(x)
        }),
    ]
}

/// The captures are borrowed as long as the closure is used.
fn moved(mut cursor: Cursor, steps: &[Step<'_>]) -> (u32, usize) {
    let call = |x| (steps[cursor.at].run)(x);
    #[cfg(written)]
    {
        cursor.at = 0;
    }
    let result = call(5);
    cursor.at += 1;
    (result, cursor.at)
}

fn main() {
    let (ten, twice) = (|x| x + 10, |x| x * 2);
    let steps = [
        Step {
            run: &ten,
            name: "ten",
        },
        Step {
            run: &twice,
            name: "twice",
        },
        Step {
            run: &|x| x,
            name: "same",
        },
    ];
    let cursor = Cursor {
        order: [1, 0, 2],
        at: 1,
    };
    let own = Cursor {
        order: [2, 1, 0],
        at: 2,
    };
    let job = Job {
        cursor: &cursor,
        own,
    };
    println!("{:?}", run(&job, &steps));
    println!("{:?}", moved(cursor, &steps));

    // With a name beside it, and by value.
    let index = Box::new(2);
    let named = move |x| format!("{}{}", steps[*index].name, (steps[*index].run)(x));
    println!("{}", named(3));
}
