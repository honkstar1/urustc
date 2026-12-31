#![deny(unsafe_code, non_camel_case_types, dead_code)]
#![deny(unfulfilled_lint_expectations)]
//! An item of a function's body is under the lint attributes of the function,
//! and of each block, statement and arm between the two.

fn block() -> u8 {
    #[allow(unsafe_code)]
    {
        unsafe fn one() -> u8 {
            1
        }
        unsafe { one() }
    }
}

fn condition(two: bool) -> u8 {
    #[allow(unsafe_code)]
    if two {
        unsafe fn two() -> u8 {
            2
        }
        return unsafe { two() };
    }
    0
}

fn arm(n: u8) -> u8 {
    match n {
        0 => 0,
        #[expect(unsafe_code)]
        _ => {
            unsafe trait Three {
                const N: u8 = 3;
            }
            unsafe impl Three for u8 {}
            <u8 as Three>::N
        }
    }
}

macro_rules! four {
    () => {{
        struct four(u8);
        impl four {
            fn unused() {}
        }
        four(4).0
    }};
}

fn expansion() -> u8 {
    #[allow(non_camel_case_types, dead_code)]
    let value = four!();
    value
}

#[cfg(after)]
#[allow(dead_code)]
fn after() {
    #[allow(unsafe_code)]
    {
        unsafe fn inside() {}
    }
    unsafe fn outside() {}
}

#[cfg(stricter)]
#[allow(unsafe_code, dead_code)]
mod stricter {
    fn stricter() {
        #[deny(unsafe_code)]
        {
            #[allow(unsafe_code)]
            {
                unsafe fn inside() {}
            }
            unsafe fn outside() {}
        }
    }
}

#[cfg(unfulfilled)]
#[allow(dead_code)]
fn unfulfilled() {
    #[expect(unsafe_code)]
    {
        fn inside() {}
    }
}

fn main() {
    println!("{} {} {} {}", block(), condition(true), arm(7), expansion());
}
