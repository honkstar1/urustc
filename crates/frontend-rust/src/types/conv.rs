//! Callable conventions: the ABI a signature selects.

use crate::configuration::Platform;

/// A signature's calling convention: Rust's, or one of the C family, each
/// also with a variadic tail after its fixed parameters (only a foreign
/// declaration or a pointer type has one). `"C-unwind"`, `"sysv64"`,
/// `"system"` and `"cdecl"` and their unwinding forms are distinct type
/// identities that lower as C's on Linux: panics abort. `"win64"` passes
/// its arguments as C's does on 64-bit Windows, and on x86-64 so does
/// `"efiapi"` ([`Conv::is_win64`]). Functions of
/// `"custom"` are assembly's to call ([`super::customconv`]). The
/// discriminant is the metadata byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Conv {
    #[default]
    Rust,
    C,
    CVariadic,
    CUnwind,
    CUnwindVariadic,
    Sysv64,
    Sysv64Variadic,
    Sysv64Unwind,
    Sysv64UnwindVariadic,
    /// `extern "rust-call"`: a source core's callable members and
    /// pointers, lowered as Rust's; its own type identity.
    RustCall,
    System,
    SystemUnwind,
    Cdecl,
    CdeclVariadic,
    CdeclUnwind,
    CdeclUnwindVariadic,
    Win64,
    Win64Unwind,
    Efiapi,
    Custom,
    SystemVariadic,
    SystemUnwindVariadic,
    Win64Variadic,
    Win64UnwindVariadic,
    EfiapiVariadic,
}

impl Conv {
    /// Every convention, by metadata byte.
    pub const ALL: [Conv; 25] = [
        Conv::Rust,
        Conv::C,
        Conv::CVariadic,
        Conv::CUnwind,
        Conv::CUnwindVariadic,
        Conv::Sysv64,
        Conv::Sysv64Variadic,
        Conv::Sysv64Unwind,
        Conv::Sysv64UnwindVariadic,
        Conv::RustCall,
        Conv::System,
        Conv::SystemUnwind,
        Conv::Cdecl,
        Conv::CdeclVariadic,
        Conv::CdeclUnwind,
        Conv::CdeclUnwindVariadic,
        Conv::Win64,
        Conv::Win64Unwind,
        Conv::Efiapi,
        Conv::Custom,
        Conv::SystemVariadic,
        Conv::SystemUnwindVariadic,
        Conv::Win64Variadic,
        Conv::Win64UnwindVariadic,
        Conv::EfiapiVariadic,
    ];

    /// Whether this is of the C family (lowered by C's convention),
    /// variadic, unwinding or not.
    pub fn is_c(self) -> bool {
        !self.is_rust()
    }

    /// Rust's convention, `"rust-call"` included.
    pub fn is_rust(self) -> bool {
        matches!(self, Conv::Rust | Conv::RustCall)
    }

    pub fn is_variadic(self) -> bool {
        matches!(
            self,
            Conv::CVariadic
                | Conv::CUnwindVariadic
                | Conv::Sysv64Variadic
                | Conv::Sysv64UnwindVariadic
                | Conv::CdeclVariadic
                | Conv::CdeclUnwindVariadic
                | Conv::SystemVariadic
                | Conv::SystemUnwindVariadic
                | Conv::Win64Variadic
                | Conv::Win64UnwindVariadic
                | Conv::EfiapiVariadic
        )
    }

    /// Whether safe functions and function pointers of this convention
    /// implement `Fn` and its kin: a written one without a variadic tail
    /// (rustc's `is_fn_trait_compatible`; before Rust 1.101 only Rust's).
    pub fn implements_fn(self) -> bool {
        !matches!(self, Conv::RustCall | Conv::Custom) && !self.is_variadic()
    }

    /// Whether functions of this convention pass their arguments as C's do
    /// on 64-bit Windows.
    pub fn is_win64(self, platform: Platform) -> bool {
        match self {
            Conv::Rust | Conv::RustCall | Conv::Custom => false,
            Conv::Sysv64
            | Conv::Sysv64Variadic
            | Conv::Sysv64Unwind
            | Conv::Sysv64UnwindVariadic => false,
            Conv::Win64
            | Conv::Win64Variadic
            | Conv::Win64Unwind
            | Conv::Win64UnwindVariadic
            | Conv::Efiapi
            | Conv::EfiapiVariadic => platform.is_x86(),
            // Those that are the platform's own.
            _ => platform.is_windows(),
        }
    }

    /// Whether `platform` has this convention: those named after x86-64
    /// are only there, and WebAssembly has no functions of `"custom"`.
    pub fn is_of(self, platform: Platform) -> bool {
        if self == Conv::Custom {
            return !platform.is_wasm();
        }
        platform.is_x86()
            || !matches!(
                self,
                Conv::Sysv64
                    | Conv::Sysv64Variadic
                    | Conv::Sysv64Unwind
                    | Conv::Sysv64UnwindVariadic
                    | Conv::Win64
                    | Conv::Win64Variadic
                    | Conv::Win64Unwind
                    | Conv::Win64UnwindVariadic
            )
    }

    /// Whether an unwind may cross this C-family convention (rustc's
    /// `fn_can_unwind` over `C { unwind }`).
    pub fn unwinds(self) -> bool {
        matches!(
            self,
            Conv::CUnwind
                | Conv::CUnwindVariadic
                | Conv::Sysv64Unwind
                | Conv::Sysv64UnwindVariadic
                | Conv::SystemUnwind
                | Conv::SystemUnwindVariadic
                | Conv::CdeclUnwind
                | Conv::CdeclUnwindVariadic
                | Conv::Win64Unwind
                | Conv::Win64UnwindVariadic
        )
    }

    /// This convention with a variadic tail, which every one of C takes
    /// (rustc's `supports_c_variadic`).
    pub fn variadic(self) -> Option<Conv> {
        match self {
            Conv::Rust | Conv::RustCall | Conv::Custom => None,
            Conv::System | Conv::SystemVariadic => Some(Conv::SystemVariadic),
            Conv::SystemUnwind | Conv::SystemUnwindVariadic => Some(Conv::SystemUnwindVariadic),
            Conv::Win64 | Conv::Win64Variadic => Some(Conv::Win64Variadic),
            Conv::Win64Unwind | Conv::Win64UnwindVariadic => Some(Conv::Win64UnwindVariadic),
            Conv::Efiapi | Conv::EfiapiVariadic => Some(Conv::EfiapiVariadic),
            Conv::C | Conv::CVariadic => Some(Conv::CVariadic),
            Conv::CUnwind | Conv::CUnwindVariadic => Some(Conv::CUnwindVariadic),
            Conv::Sysv64 | Conv::Sysv64Variadic => Some(Conv::Sysv64Variadic),
            Conv::Sysv64Unwind | Conv::Sysv64UnwindVariadic => Some(Conv::Sysv64UnwindVariadic),
            Conv::Cdecl | Conv::CdeclVariadic => Some(Conv::CdeclVariadic),
            Conv::CdeclUnwind | Conv::CdeclUnwindVariadic => Some(Conv::CdeclUnwindVariadic),
        }
    }

    /// The fixed convention an ABI string names in the C family.
    pub fn of_c_family(abi: &str) -> Option<Conv> {
        match abi {
            "C" => Some(Conv::C),
            "C-unwind" => Some(Conv::CUnwind),
            "sysv64" => Some(Conv::Sysv64),
            "sysv64-unwind" => Some(Conv::Sysv64Unwind),
            "system" => Some(Conv::System),
            "system-unwind" => Some(Conv::SystemUnwind),
            "cdecl" => Some(Conv::Cdecl),
            "cdecl-unwind" => Some(Conv::CdeclUnwind),
            "win64" => Some(Conv::Win64),
            "win64-unwind" => Some(Conv::Win64Unwind),
            "efiapi" => Some(Conv::Efiapi),
            "custom" => Some(Conv::Custom),
            _ => None,
        }
    }

    /// The types view's name of a convention other than Rust's (the
    /// reference's).
    pub fn name(self) -> &'static str {
        match self {
            Conv::CUnwind | Conv::CUnwindVariadic => "CUnwind",
            Conv::Sysv64 | Conv::Sysv64Variadic => "Sysv64",
            Conv::Sysv64Unwind | Conv::Sysv64UnwindVariadic => "Sysv64Unwind",
            Conv::RustCall => "RustCall",
            Conv::System | Conv::SystemVariadic => "System",
            Conv::SystemUnwind | Conv::SystemUnwindVariadic => "SystemUnwind",
            Conv::Cdecl | Conv::CdeclVariadic => "Cdecl",
            Conv::CdeclUnwind | Conv::CdeclUnwindVariadic => "CdeclUnwind",
            Conv::Win64 | Conv::Win64Variadic => "Win64",
            Conv::Win64Unwind | Conv::Win64UnwindVariadic => "Win64Unwind",
            Conv::Efiapi | Conv::EfiapiVariadic => "EfiApi",
            Conv::Custom => "Custom",
            _ => "C",
        }
    }

    /// C's (fixed) convention when `c`, else Rust's.
    pub fn of(c: bool) -> Conv {
        if c { Conv::C } else { Conv::Rust }
    }
}
