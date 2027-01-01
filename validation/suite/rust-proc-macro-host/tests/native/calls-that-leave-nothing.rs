//! A call may leave no tokens where a block ends. The block has no value then,
//! as if the call were not there.
use introspect::echo;

fn function() {
    echo!()
}

fn branches(taken: bool) -> u8 {
    if taken {
        echo!()
    } else {
        echo! {}
    }
    let closure = || {
        #[allow(unused_must_use)]
        echo!()
    };
    closure();
    match taken {
        true => {
            echo!()
        }
        false => echo!(()),
    }
    let value = {
        echo!();
        echo!(7)
    };
    value
}

fn main() {
    function();
    println!("{} {}", branches(true), branches(false));
}
