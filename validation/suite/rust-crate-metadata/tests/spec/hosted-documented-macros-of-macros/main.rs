//! Macros that a macro of another crate wrote, with documentation in them. A
//! comment of one line ends where its line does, and the code behind it is
//! code.

extern crate guest;

mod thousands {
    guest::kilo!();
}

mod dozens {
    guest::dozen!();
}

fn main() {
    let amount = thousands::Amount {
        value: 5000,
        sign: 'k',
    };
    println!("{amount:?}");
    println!("{}", thousands::convert::from_base(amount.value));
    println!("{}", dozens::convert::from_base(60));
    let dozen = dozens::Amount {
        value: 12,
        sign: 'd',
    };
    println!("{dozen:?}");
    let own: [&str; 3] = guest::kilo!(own text);
    println!("{own:?}");
    let given = guest::dozen!(text:
        /// outside
        #[inline]
        name);
    println!("{given:?}");
}
