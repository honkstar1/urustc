//! `$action;` is a statement. If the `expr` fragment holds a macro call, the
//! call stands there as `emit!(..);` would: it may expand to several
//! statements. In the middle of an expression it is one expression.

macro_rules! when {
    ($condition:expr, $action:expr) => {
        if $condition {
            $action;
        }
    };
}

macro_rules! twice {
    ($action:expr) => {
        $action;
        $action;
    };
}

/// Three statements, one of them a `let`.
macro_rules! add {
    ($sum:ident, $value:expr) => {
        let value = $value;
        $sum += value;
        print!("+{value} ");
    };
}

#[cfg(in_expression)]
macro_rules! keep {
    ($action:expr) => {
        let _ = $action;
    };
}

fn main() {
    let mut sum = 0;
    when!(sum == 0, add!(sum, 2));
    when!(sum == 0, add!(sum, 100));
    twice!(add!(sum, 3));
    twice!(when!(sum > 5, add!(sum, sum)));
    println!("= {sum}");
    #[cfg(in_expression)]
    keep!(add!(sum, 1));
}
