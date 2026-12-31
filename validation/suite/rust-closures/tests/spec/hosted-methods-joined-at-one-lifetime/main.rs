//! `if` joins two methods of `impl<'t> Node<'t>` at a function pointer. `'t` is
//! the impl's and no lifetime of each call, so the pointer's type has it for
//! one `'t`: `for<'n> fn(&'n Node<'t>) -> Option<Node<'t>>`.

#[derive(Clone, Copy)]
struct Node<'t> {
    words: &'t [&'t str],
    at: usize,
}

impl<'t> Node<'t> {
    fn next(&self) -> Option<Node<'t>> {
        let at = self.at + 1;
        (at < self.words.len()).then_some(Node { at, ..*self })
    }

    fn previous(&self) -> Option<Node<'t>> {
        let at = self.at.checked_sub(1)?;
        Some(Node { at, ..*self })
    }

    fn word(&self) -> &'t str {
        self.words[self.at]
    }
}

/// `T` is one type, for which `step` has to work.
fn last<T, F: Fn(&T) -> Option<T>>(mut from: T, step: F) -> T {
    while let Some(next) = step(&from) {
        from = next;
    }
    from
}

fn end<'t>(node: Node<'t>, forward: bool) -> &'t str {
    let step = if forward { Node::next } else { Node::previous };
    last(node, step).word()
}

fn both_ends<'t>(node: Node<'t>) -> [&'t str; 2] {
    let steps = [Node::<'t>::previous, Node::<'t>::next];
    steps.map(|step| last(node, step).word())
}

/// A closure that joins a method has the method's type.
fn stays<'t>(node: Node<'t>, stay: bool) -> &'t str {
    let step = match stay {
        false => Node::next,
        true => |_: &Node<'t>| None,
    };
    last(node, step).word()
}

#[cfg(every_lifetime)]
fn steps(forward: bool) -> for<'n, 't> fn(&'n Node<'t>) -> Option<Node<'t>> {
    let step = if forward { Node::next } else { Node::previous };
    step
}

#[cfg(longer)]
fn forever(node: Node) -> &'static str {
    let step = if node.at > 0 {
        Node::<'static>::next
    } else {
        Node::previous
    };
    last(node, step).word()
}

fn main() {
    let words: Vec<&str> = "one two three".split(' ').collect();
    let node = Node {
        words: &words,
        at: 1,
    };
    println!("{} {}", end(node, true), end(node, false));
    println!("{:?}", both_ends(node));
    println!("{} {}", stays(node, true), stays(node, false));
}
