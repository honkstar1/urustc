//! Each call of `unit!` exports a macro whose rules have documentation
//! comments of all kinds.

macro_rules! unit {
    ($name:ident, $factor:literal, $d:tt) => {
        #[macro_export]
        macro_rules! $name {
            () => {
                /// How much of it there is.
                #[derive(Debug)]
                pub struct Amount {
                    /// In the base unit.
                    pub value: u32, /// The unit's "name" \ sign.
                    pub sign: char,
                }

                pub mod convert {
                    //! Conversions.
                    /*! Both ways,
                        on two lines. */

                    /** `/// of one` */ pub fn from_base(value: u32) -> u32 { value / $factor }
                }
            };
            // A matcher can ask for an attribute too.
            (text: $d(#[$d text:meta])* $d item:ident) => {
                [$d(stringify!($d text),)* stringify!($d item)]
            };
            (own text) => {
                $crate::$name!(text:
                    /// from inside
                    /// $ twice
                    Amount)
            };
        }
    };
}

unit!(kilo, 1000, $);
unit!(dozen, 12, $);
