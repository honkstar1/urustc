use crate::fundamental_type_h::FundamentalType;
use std::ffi::CStr;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Architecture(pub u8);
impl Architecture {
    pub const X86_64: Self = Self(0);
    pub const Wasm32: Self = Self(1);
    pub const AArch64: Self = Self(2);
    pub const I386: Self = Self(3);
    pub const Wasm64: Self = Self(4);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Environment(pub u8);
impl Environment {
    pub const Linux: Self = Self(0);
    pub const Darwin: Self = Self(1);
    pub const Freestanding: Self = Self(2);
    pub const WasiPreview1: Self = Self(3);
    pub const Emscripten: Self = Self(4);
    pub const Windows: Self = Self(5);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectFormat(pub u8);
impl ObjectFormat {
    pub const Elf: Self = Self(0);
    pub const MachO: Self = Self(1);
    pub const WebAssembly: Self = Self(2);
    pub const Coff: Self = Self(3);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallingConvention(pub u8);
impl CallingConvention {
    pub const SysVAmd64: Self = Self(0);
    pub const DarwinAmd64: Self = Self(1);
    pub const WasmBasicC: Self = Self(2);
    pub const Aapcs64: Self = Self(3);
    pub const DarwinAarch64: Self = Self(4);
    pub const SysVI386: Self = Self(5);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberFunctionTag(pub u8);
impl MemberFunctionTag {
    pub const Function: Self = Self(0);
    pub const Adjustment: Self = Self(1);
}
/// The rules by which C++ classes are laid out, entities named and functions
/// of the language run.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CxxAbiFamily(pub u8);
impl CxxAbiFamily {
    pub const Itanium: Self = Self(0);
    pub const Microsoft: Self = Self(1);
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CxxAbi {
    pub family: CxxAbiFamily,
    /// A class's tables are emitted with its first non-inline virtual function.
    pub key_functions: bool,
    /// Constructors and destructors have a second function for a base subobject.
    pub base_structor_variants: bool,
    /// A virtual destructor is emitted with the function that also deletes.
    pub deleting_destructor_variant: bool,
    /// A virtual destructor with virtual bases or in a vftable has a deleting
    /// destructor that takes flags and also destroys arrays.
    pub vector_deleting_destructors: bool,
    /// A constructor's result is the address of its object.
    pub constructor_result_is_this: bool,
    /// A function destroys its own by-value parameters, not its caller.
    pub callee_destroys_parameters: bool,
    /// A non-static member function returns every class through memory.
    pub member_class_results_indirect: bool,
    /// An array cookie is at the start of the allocation, not before the first
    /// element.
    pub array_cookie_first: bool,
    /// A two-argument `operator delete[]` asks for an array cookie.
    pub sized_array_delete_cookie: bool,
    /// An array size that overflows is passed to `operator new` as all ones.
    pub new_length_overflow_all_ones: bool,
    /// `throw()` is a filter of the types that may pass, not `noexcept`.
    pub exception_filters: bool,
    /// A handler tells the runtime that it has the exception.
    pub catch_handlers_begin: bool,
    /// Destructors run while unwinding are functions of their own.
    pub outlined_unwind_actions: bool,
    /// A callee known not to throw needs no unwind state, even by its type.
    pub elides_unwind_states: bool,
    /// The function that registers a thread's exit callback takes the object
    /// (and module) as well.
    pub exit_callback_takes_object: bool,
    /// The function that begins a guarded initialization returns whether to run it.
    pub guard_acquire_result: bool,
    /// Objects share the functions that initialize and reach a `thread_local`.
    pub shared_thread_local_wrappers: bool,
    /// A unit guards its thread-local initialization itself.
    pub guarded_thread_initialization: bool,
    /// `delete` calls a global `operator delete` that takes the size, where the
    /// size is known.
    pub sized_global_delete: bool,
    /// A vtable points to its class's type_info.
    pub type_info_in_vtables: bool,
    /// A pointer to a member function is a pair of integers to the platform's
    /// calling convention.
    pub integer_member_function_pointers: bool,
    /// C has the inline functions of C++.
    pub mergeable_c_inline: bool,
    pub word_bytes: u8,
    pub member_function_tag: MemberFunctionTag,
    pub indirect_member_function: bool,
    pub structor_returns_this: bool,
    pub guard_bytes: u8,
}
impl CxxAbi {
    /// Whether the behaviour of this ABI is Microsoft's, not Itanium's.
    #[inline]
    pub const fn is_microsoft(&self) -> bool {
        self.family.0 == CxxAbiFamily::Microsoft.0
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteOrder(pub u8);
impl ByteOrder {
    pub const Little: Self = Self(0);
    pub const Big: Self = Self(1);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtendedFloat(pub u8);
impl ExtendedFloat {
    pub const X87: Self = Self(0);
    pub const Binary64: Self = Self(1);
    pub const Binary128: Self = Self(2);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target(pub u8);
impl Target {
    pub const Linux: Self = Self(0);
    pub const MacOS: Self = Self(1);
    pub const Wasm32: Self = Self(2);
    pub const Wasi: Self = Self(3);
    pub const Emscripten: Self = Self(4);
    pub const AArch64Linux: Self = Self(5);
    pub const AArch64MacOS: Self = Self(6);
    pub const I386Linux: Self = Self(7);
    pub const Wasm64: Self = Self(8);
    /// 64-bit Windows with the GNU environment.
    pub const Windows: Self = Self(9);
    /// 64-bit Windows with the MSVC environment, for C and C++.
    pub const WindowsMsvc: Self = Self(10);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WasmFunctionAttribute(pub u8);
impl WasmFunctionAttribute {
    pub const None: Self = Self(0);
    pub const ImportModule: Self = Self(1);
    pub const ImportName: Self = Self(2);
    pub const ExportName: Self = Self(3);
}

pub fn wasm_function_attribute(mut text: &[u8], mut length: usize) -> WasmFunctionAttribute {
    if length > 4 && &text[..2] == b"__" && &text[length - 2..length] == b"__" {
        text = &text[2..];
        length -= 4;
    }
    static NAMES: [&[u8]; 3] = [b"import_module", b"import_name", b"export_name"];
    for (i, name_entry) in NAMES.iter().enumerate() {
        if name_entry.len() == length && *name_entry == &text[..length] {
            return WasmFunctionAttribute(i as u8 + 1);
        }
    }
    WasmFunctionAttribute::None
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataLayout {
    pub pointer_bytes: u8,
    pub long_bytes: u8,
    pub long_double_bytes: u8,
    pub long_double_alignment: u8,
    pub long_double_format: ExtendedFloat,
    pub byte_order: ByteOrder,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Description {
    pub architecture: Architecture,
    pub environment: Environment,
    pub object_format: ObjectFormat,
    pub calling_convention: CallingConvention,
    pub layout: DataLayout,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizationModel {
    pub scaled_memory_operands: bool,
    pub locals_survive_calls: bool,
    pub floating_literal_loads: bool,
    pub packed_i32_multiply: bool,
    pub floating_registers: u8,
    pub pairs_float_stores: bool,
}

pub const fn is_wasm(target: Target) -> bool {
    target.0 == Target::Wasm32.0
        || target.0 == Target::Wasm64.0
        || target.0 == Target::Wasi.0
        || target.0 == Target::Emscripten.0
}
pub const fn is_bare_wasm(target: Target) -> bool {
    target.0 == Target::Wasm32.0 || target.0 == Target::Wasm64.0
}
pub const fn is_aarch64(target: Target) -> bool {
    target.0 == Target::AArch64Linux.0 || target.0 == Target::AArch64MacOS.0
}
pub const fn is_x86_64(target: Target) -> bool {
    matches!(describe(target).architecture, Architecture::X86_64)
}
pub const fn is_i386(target: Target) -> bool {
    target.0 == Target::I386Linux.0
}
pub const bit_int_max_width: u32 = 128;

pub const fn bit_int_bytes(width: u32) -> u32 {
    if width <= 8 {
        1
    } else if width <= 16 {
        2
    } else if width <= 32 {
        4
    } else if width <= 64 {
        8
    } else {
        16
    }
}
pub const fn bit_int_alignment(target: Target, width: u32) -> u32 {
    if width > 64 && !is_aarch64(target) {
        8
    } else {
        bit_int_bytes(width)
    }
}
pub const fn is_darwin(target: Target) -> bool {
    target.0 == Target::MacOS.0 || target.0 == Target::AArch64MacOS.0
}
pub const fn is_windows(target: Target) -> bool {
    target.0 == Target::Windows.0 || target.0 == Target::WindowsMsvc.0
}
pub const fn is_msvc(target: Target) -> bool {
    target.0 == Target::WindowsMsvc.0
}
/// Whether `wchar_t` is a UTF-16 code unit.
pub const fn short_wide_character(target: Target) -> bool {
    is_msvc(target)
}
/// Whether `wchar_t` is unsigned.
pub const fn unsigned_wide_character(target: Target) -> bool {
    target.0 == Target::AArch64Linux.0 || short_wide_character(target)
}
pub const inline_atomic_max_bytes: u32 = 8;

pub const fn is_inline_atomic_size(bytes: u64) -> bool {
    bytes != 0 && bytes <= inline_atomic_max_bytes as u64 && (bytes & (bytes - 1)) == 0
}
pub const fn pointer_va_list(target: Target) -> bool {
    is_wasm(target) || is_i386(target) || is_msvc(target) || target.0 == Target::AArch64MacOS.0
}
pub const fn data_layout(target: Target) -> DataLayout {
    if target.0 == Target::AArch64MacOS.0 {
        DataLayout {
            pointer_bytes: 8,
            long_bytes: 8,
            long_double_bytes: 8,
            long_double_alignment: 8,
            long_double_format: ExtendedFloat::Binary64,
            byte_order: ByteOrder::Little,
        }
    } else if is_i386(target) {
        DataLayout {
            pointer_bytes: 4,
            long_bytes: 4,
            long_double_bytes: 12,
            long_double_alignment: 4,
            long_double_format: ExtendedFloat::X87,
            byte_order: ByteOrder::Little,
        }
    } else if target.0 == Target::Wasm64.0 {
        DataLayout {
            pointer_bytes: 8,
            long_bytes: 8,
            long_double_bytes: 16,
            long_double_alignment: 16,
            long_double_format: ExtendedFloat::Binary128,
            byte_order: ByteOrder::Little,
        }
    } else if is_wasm(target) {
        DataLayout {
            pointer_bytes: 4,
            long_bytes: 4,
            long_double_bytes: 16,
            long_double_alignment: if target.0 == Target::Emscripten.0 {
                8
            } else {
                16
            },
            long_double_format: ExtendedFloat::Binary128,
            byte_order: ByteOrder::Little,
        }
    } else if is_msvc(target) {
        DataLayout {
            pointer_bytes: 8,
            long_bytes: 4,
            long_double_bytes: 8,
            long_double_alignment: 8,
            long_double_format: ExtendedFloat::Binary64,
            byte_order: ByteOrder::Little,
        }
    } else {
        DataLayout {
            pointer_bytes: 8,
            long_bytes: if is_windows(target) { 4 } else { 8 },
            long_double_bytes: 16,
            long_double_alignment: 16,
            long_double_format: if target.0 == Target::AArch64Linux.0 {
                ExtendedFloat::Binary128
            } else {
                ExtendedFloat::X87
            },
            byte_order: ByteOrder::Little,
        }
    }
}
/// `long`, or `long long` where a pointer is wider than `long`.
pub const fn word_integer(target: Target) -> FundamentalType {
    let layout = data_layout(target);
    if layout.pointer_bytes > layout.long_bytes {
        FundamentalType::LongLongInt
    } else {
        FundamentalType::LongInt
    }
}
/// The signed integer type of `ptrdiff_t` and `intptr_t`.
pub const fn pointer_integer(target: Target) -> FundamentalType {
    if is_i386(target) {
        FundamentalType::Int
    } else {
        word_integer(target)
    }
}
/// The unsigned type of `int`, `long` or `long long`.
pub const fn unsigned_integer(signed: FundamentalType) -> FundamentalType {
    match signed {
        FundamentalType::Int => FundamentalType::UnsignedInt,
        FundamentalType::LongInt => FundamentalType::UnsignedLongInt,
        _ => FundamentalType::UnsignedLongLongInt,
    }
}
/// The integer type that `wchar_t` has the representation of.
pub const fn wide_character_integer(target: Target) -> FundamentalType {
    if short_wide_character(target) {
        FundamentalType::UnsignedShortInt
    } else if unsigned_wide_character(target) {
        FundamentalType::UnsignedInt
    } else {
        FundamentalType::Int
    }
}
/// The type that `wchar_t` is promoted to.
pub const fn promoted_wide_character(target: Target) -> FundamentalType {
    if unsigned_wide_character(target) && !short_wide_character(target) {
        FundamentalType::UnsignedInt
    } else {
        FundamentalType::Int
    }
}
pub const fn default_new_alignment(target: Target) -> u32 {
    if target.0 == Target::Emscripten.0 {
        8
    } else {
        16
    }
}
pub const fn describe(target: Target) -> Description {
    Description {
        architecture: if is_aarch64(target) {
            Architecture::AArch64
        } else if target.0 == Target::Wasm64.0 {
            Architecture::Wasm64
        } else if is_wasm(target) {
            Architecture::Wasm32
        } else if is_i386(target) {
            Architecture::I386
        } else {
            Architecture::X86_64
        },
        environment: if is_darwin(target) {
            Environment::Darwin
        } else if target.0 == Target::Wasi.0 {
            Environment::WasiPreview1
        } else if target.0 == Target::Emscripten.0 {
            Environment::Emscripten
        } else if is_bare_wasm(target) {
            Environment::Freestanding
        } else if is_windows(target) {
            Environment::Windows
        } else {
            Environment::Linux
        },
        object_format: if is_darwin(target) {
            ObjectFormat::MachO
        } else if is_wasm(target) {
            ObjectFormat::WebAssembly
        } else if is_windows(target) {
            ObjectFormat::Coff
        } else {
            ObjectFormat::Elf
        },
        // (Rust's functions have the same convention on Windows as on Linux.
        // Those of C state another one themselves.)
        calling_convention: if target.0 == Target::AArch64MacOS.0 {
            CallingConvention::DarwinAarch64
        } else if target.0 == Target::AArch64Linux.0 {
            CallingConvention::Aapcs64
        } else if target.0 == Target::MacOS.0 {
            CallingConvention::DarwinAmd64
        } else if is_wasm(target) {
            CallingConvention::WasmBasicC
        } else if is_i386(target) {
            CallingConvention::SysVI386
        } else {
            CallingConvention::SysVAmd64
        },
        layout: data_layout(target),
    }
}
pub const fn needs_aggregate_shape(target: Target) -> bool {
    is_wasm(target) || is_aarch64(target)
}
pub const fn optimization_model(target: Target) -> OptimizationModel {
    if is_aarch64(target) {
        OptimizationModel {
            scaled_memory_operands: true,
            locals_survive_calls: false,
            floating_literal_loads: false,
            packed_i32_multiply: true,
            floating_registers: 32,
            pairs_float_stores: false,
        }
    } else if is_wasm(target) {
        OptimizationModel {
            scaled_memory_operands: false,
            locals_survive_calls: true,
            floating_literal_loads: false,
            packed_i32_multiply: true,
            floating_registers: 16,
            pairs_float_stores: false,
        }
    } else {
        OptimizationModel {
            scaled_memory_operands: true,
            locals_survive_calls: false,
            floating_literal_loads: true,
            packed_i32_multiply: false,
            floating_registers: 16,
            pairs_float_stores: true,
        }
    }
}
pub const fn has_gnu_sincos(target: Target) -> bool {
    describe(target).environment.0 == Environment::Linux.0
}
/// Whether vector code has a register to spare for a second running sum.
pub const fn splits_integer_reductions(target: Target) -> bool {
    matches!(describe(target).architecture, Architecture::X86_64)
}
/// Linux on x86-64 or Arm64, where the optimizations that were measured on
/// both processors run.
pub const fn is_linux64(target: Target) -> bool {
    matches!(target, Target::Linux | Target::AArch64Linux)
}
/// The targets of [`is_linux64`] and every WebAssembly target.
pub const fn is_linux64_or_wasm(target: Target) -> bool {
    is_linux64(target) || is_wasm(target)
}
// (Each caller reads one or two fields; inlined, only those are computed.)
#[inline(always)]
pub const fn cxx_abi(target: Target) -> CxxAbi {
    let microsoft = is_msvc(target);
    CxxAbi {
        family: if microsoft {
            CxxAbiFamily::Microsoft
        } else {
            CxxAbiFamily::Itanium
        },
        key_functions: !microsoft,
        base_structor_variants: !microsoft,
        deleting_destructor_variant: !microsoft,
        vector_deleting_destructors: microsoft,
        constructor_result_is_this: microsoft,
        callee_destroys_parameters: microsoft,
        member_class_results_indirect: microsoft,
        array_cookie_first: microsoft,
        sized_array_delete_cookie: !microsoft,
        new_length_overflow_all_ones: microsoft,
        sized_global_delete: microsoft,
        exception_filters: !microsoft,
        catch_handlers_begin: !microsoft,
        outlined_unwind_actions: microsoft,
        elides_unwind_states: microsoft,
        exit_callback_takes_object: !microsoft,
        guard_acquire_result: !microsoft,
        shared_thread_local_wrappers: !microsoft,
        guarded_thread_initialization: !microsoft,
        type_info_in_vtables: !microsoft,
        integer_member_function_pointers: !microsoft,
        mergeable_c_inline: microsoft,
        word_bytes: data_layout(target).pointer_bytes,
        member_function_tag: if is_wasm(target) || is_aarch64(target) {
            MemberFunctionTag::Adjustment
        } else {
            MemberFunctionTag::Function
        },
        indirect_member_function: is_wasm(target),
        structor_returns_this: is_wasm(target) || target.0 == Target::AArch64MacOS.0,
        guard_bytes: if is_wasm(target) || microsoft { 4 } else { 8 },
    }
}
pub const fn aggregate_integer_carriers(target: Target) -> bool {
    describe(target).calling_convention.0 == CallingConvention::SysVAmd64.0
        || describe(target).calling_convention.0 == CallingConvention::DarwinAmd64.0
}
pub fn spelling(target: Target) -> &'static CStr {
    match target {
        Target::Linux => c"linux",
        Target::MacOS => c"macos",
        Target::Wasm32 => c"wasm32-unknown-unknown",
        Target::Wasm64 => c"wasm64-unknown-unknown",
        Target::Wasi => c"wasm32-wasip1",
        Target::Emscripten => c"wasm32-unknown-emscripten",
        Target::AArch64MacOS => c"arm64-apple-macos11",
        Target::AArch64Linux => c"aarch64-linux-gnu",
        Target::I386Linux => c"i386-linux-gnu",
        Target::Windows => c"x86_64-w64-windows-gnu",
        Target::WindowsMsvc => c"x86_64-pc-windows-msvc",
        _ => c"",
    }
}
pub fn lowir_spelling(target: Target) -> &'static CStr {
    static NAMES: [&CStr; 11] = [
        c"linux",
        c"macos",
        c"wasm32",
        c"wasi",
        c"emscripten",
        c"aarch64",
        c"arm64_macos",
        c"i386",
        c"wasm64",
        c"windows",
        c"windows_msvc",
    ];
    NAMES[target.0 as usize]
}
pub const kTargetCount: u32 = Target::WindowsMsvc.0 as u32 + 1;

/// The names that compiled code calls or refers to in the runtime libraries
/// of Windows.
pub mod windows_runtime {
    use super::Target;

    pub const PURE_CALL: &[u8] = b"_purecall";
    /// `std::terminate`, for Microsoft's target.
    pub const TERMINATE: &[u8] = b"__std_terminate";
    pub const THROW: &[u8] = b"_CxxThrowException";
    /// The personality of frames with C++ exception states.
    pub const CXX_FRAME_HANDLER: &[u8] = b"__CxxFrameHandler3";
    /// The personality of frames with `__try`.
    pub const SEH_HANDLER: &[u8] = b"__C_specific_handler";
    /// What guards a local static, in the order header, footer, abort.
    pub const GUARD_CALLS: [&[u8]; 3] = [
        b"_Init_thread_header",
        b"_Init_thread_footer",
        b"_Init_thread_abort",
    ];
    pub const GUARD_EPOCH: &[u8] = b"_Init_thread_epoch";
    /// Registers a thread-local's destructor.
    pub const THREAD_ATEXIT: &[u8] = b"__tlregdtor";
    /// The image's object that names the callback that runs `.CRT$XD*`.
    pub const DYNAMIC_TLS_CALLBACK: &str = "__dyn_tls_init";
    pub const TLS_ON_DEMAND_INIT: &[u8] = b"__dyn_tls_on_demand_init";
    pub const TLS_INDEX: &std::ffi::CStr = c"_tls_index";

    /// The stack probe, which Microsoft's and MinGW's libraries name
    /// differently.
    pub fn stack_probe(target: Target) -> &'static std::ffi::CStr {
        if super::is_msvc(target) {
            c"__chkstk"
        } else {
            c"___chkstk_ms"
        }
    }
}
