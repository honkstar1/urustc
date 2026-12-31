//! The lints this compiler emits: their names and default levels, and the
//! groups that cover them.

use super::Level;

/// Declares the lints, one per line: variant, name and default level.
macro_rules! lints {
    ($($(#[$doc:meta])* $lint:ident = $name:literal, $level:ident;)*) => {
        /// The lints this compiler emits.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Lint {
            $($(#[$doc])* $lint,)*
        }

        /// Every lint, in the order of the variants.
        pub(super) static LINTS: [Lint; COUNT] = [$(Lint::$lint,)*];

        /// The name of each.
        const NAMES: [&str; COUNT] = [$($name,)*];

        /// The number of lints.
        pub(super) const COUNT: usize = [$(Level::$level,)*].len();

        /// The default level of each.
        pub(super) const DEFAULTS: [Level; COUNT] = [$(Level::$level,)*];

        impl Lint {
            pub fn name(self) -> &'static str {
                match self {
                    $(Lint::$lint => $name,)*
                }
            }
        }
    };
}

lints! {
    UnusedMustUse = "unused_must_use", Warn;
    UnusedAttributes = "unused_attributes", Warn;
    MisplacedDiagnosticAttributes = "misplaced_diagnostic_attributes", Warn;
    MalformedDiagnosticAttributes = "malformed_diagnostic_attributes", Warn;
    MalformedDiagnosticFormatLiterals = "malformed_diagnostic_format_literals", Warn;
    /// One behind a feature gate the crate does not request is unknown too.
    UnknownDiagnosticAttributes = "unknown_diagnostic_attributes", Warn;
    ConflictingReprHints = "conflicting_repr_hints", Deny;
    UnreachablePatterns = "unreachable_patterns", Warn;
    /// The default is that of edition 2024.
    StaticMutRefs = "static_mut_refs", Deny;
    /// The default is that of edition 2024.
    UnsafeOpInUnsafeFn = "unsafe_op_in_unsafe_fn", Warn;
    InvalidAtomicOrdering = "invalid_atomic_ordering", Deny;
    UnreachablePub = "unreachable_pub", Allow;
    MissingDocs = "missing_docs", Allow;
    /// [`crate::sysroot::deprecation`].
    Deprecated = "deprecated", Warn;
    /// [`super::expect`].
    UnfulfilledLintExpectations = "unfulfilled_lint_expectations", Warn;
    /// [`super::provenance`].
    ImplicitProvenanceCasts = "implicit_provenance_casts", Allow;
    /// The source transmutes: [`super::provenance`].
    PtrToIntegerTransmuteInConsts = "ptr_to_integer_transmute_in_consts", Warn;
    /// [`super::editions`].
    Rust2021IncompatibleOrPatterns = "rust_2021_incompatible_or_patterns", Allow;
    /// [`super::nullargs`], [`super::libcalls`].
    InvalidNullArguments = "invalid_null_arguments", Deny;
    /// [`crate::types::foreign::BodyLint`].
    FfiUnwindCalls = "ffi_unwind_calls", Allow;
    /// A second direct `#[test]`.
    DuplicateMacroAttributes = "duplicate_macro_attributes", Warn;
    /// [`crate::sysroot::impl_stability`].
    IneffectiveUnstableTraitImpl = "ineffective_unstable_trait_impl", Deny;
    /// [`super::globs`].
    HiddenGlobReexports = "hidden_glob_reexports", Warn;
    /// Before edition 2021 (typing reports an `a...b` pattern as it reaches
    /// it).
    EllipsisInclusiveRangePatterns = "ellipsis_inclusive_range_patterns", Warn;
    /// Edition 2015's anonymous trait parameters, [`super::editions`].
    AnonymousParameters = "anonymous_parameters", Warn;
    /// Before edition 2021 (a trait object type without `dyn`, [`super::editions`]).
    BareTraitObjects = "bare_trait_objects", Warn;
    /// [`super::autorefs`].
    DangerousImplicitAutorefs = "dangerous_implicit_autorefs", Deny;
    /// [`super::docattrs`]: `doc(masked)` off an `extern crate`.
    InvalidDocAttributes = "invalid_doc_attributes", Warn;
    /// The literals of a rustc command line's crate; the course modes' are
    /// errors.
    OverflowingLiterals = "overflowing_literals", Deny;
    /// [`super::targets`]: without the feature `async_fn_track_caller`.
    UngatedAsyncFnTrackCaller = "ungated_async_fn_track_caller", Warn;
    /// [`super::unusedmut`].
    UnusedMut = "unused_mut", Warn;
    /// [`super::delimiters`].
    UnusedParens = "unused_parens", Warn;
    /// [`super::delimiters`].
    UnusedBraces = "unused_braces", Warn;
    /// What `--check-cfg` does not expect ([`crate::expand::unexpected`]).
    UnexpectedCfgs = "unexpected_cfgs", Warn;
    /// [`super::longeval`].
    LongRunningConstEval = "long_running_const_eval", Deny;
    /// Reported on request ([`super::deadcode`]).
    DeadCode = "dead_code", Allow;
    /// Reported on request ([`super::unreachable`]).
    UnreachableCode = "unreachable_code", Allow;
    /// Warn on rustc's command line ([`super::naming`]).
    NonCamelCaseTypes = "non_camel_case_types", Allow;
    /// The functions that configuration removes; one that stays is an error
    /// ([`super::linkage`]).
    VarargsWithoutPattern = "varargs_without_pattern", Deny;
    /// Typing reports the arguments as it reaches them, [`super::unsafeops`].
    LateBoundLifetimeArguments = "late_bound_lifetime_arguments", Warn;
    /// Warn on rustc's command line ([`super::interface`]).
    PrivateBounds = "private_bounds", Allow;
    /// [`super::packed`].
    AlignedFieldsInPacked = "aligned_fields_in_packed", Deny;
    /// `#[no_link]`.
    NoLinkAttributes = "no_link_attributes", Deny;
    /// [`super::externs`].
    UnusedCrateDependencies = "unused_crate_dependencies", Allow;
    /// [`super::knownpanics`].
    ArithmeticOverflow = "arithmetic_overflow", Deny;
    /// [`super::knownpanics`].
    UnconditionalPanic = "unconditional_panic", Deny;
    /// [`super::unsafeops`].
    CoherenceLeakCheck = "coherence_leak_check", Warn;
    /// Typing reports the call as it reaches it, [`super::unsafeops`].
    MethodCallOnDivergingInferVar = "method_call_on_diverging_infer_var", Warn;
    /// [`super::underscore`].
    LetUnderscoreLock = "let_underscore_lock", Deny;
    /// [`super::underscore`].
    LetUnderscoreDropGuard = "let_underscore_drop_guard", Deny;
    /// [`super::uninhabited`].
    UninhabitedStatic = "uninhabited_static", Deny;
    /// [`crate::sysroot::unstable_paths`].
    UnstableImports = "unstable_imports", Deny;
    FloatLiteralF32Fallback = "float_literal_f32_fallback", Warn;
    /// [`super::runtimesymbols`].
    InvalidRuntimeSymbolDefinitions = "invalid_runtime_symbol_definitions", Deny;
    SuspiciousRuntimeSymbolDefinitions = "suspicious_runtime_symbol_definitions", Warn;
    /// Expansion reports it, [`crate::expand`].
    UnreachableCfgSelectPredicates = "unreachable_cfg_select_predicates", Warn;
    /// Expansion reports it.
    SemicolonInExpressionsFromNonLocalMacros =
        "semicolon_in_expressions_from_non_local_macros", Warn;
    RepeatedReprs = "repeated_reprs", Warn;
    RawBorrowsViaReferences = "raw_borrows_via_references", Allow;
    /// Only the group `warnings` names it: rustc does not know its name.
    UnsafePanicHandlers = "unsafe_panic_handlers", Warn;
    /// [`super::targets`].
    UselessDeprecated = "useless_deprecated", Deny;
    /// [`super::names`].
    UnknownLints = "unknown_lints", Warn;
    RenamedAndRemovedLints = "renamed_and_removed_lints", Warn;
    /// [`super::forms`].
    IllFormedAttributeInput = "ill_formed_attribute_input", Deny;
    UnknownCrateTypes = "unknown_crate_types", Deny;
    DuplicateFeatures = "duplicate_features", Deny;
    InvalidMacroExportArguments = "invalid_macro_export_arguments", Deny;
    /// [`super::unsafecode`].
    UnsafeCode = "unsafe_code", Allow;
    NoMangleConstItems = "no_mangle_const_items", Deny;
    UnsafeAttrOutsideUnsafe = "unsafe_attr_outside_unsafe", Allow;
    /// [`super::libcalls`].
    UndroppedManuallyDrops = "undropped_manually_drops", Deny;
    DroppingReferences = "dropping_references", Warn;
    DroppingCopyTypes = "dropping_copy_types", Warn;
    ForgettingReferences = "forgetting_references", Warn;
    ForgettingCopyTypes = "forgetting_copy_types", Warn;
    EnumIntrinsicsNonEnums = "enum_intrinsics_non_enums", Deny;
    InvalidFromUtf8 = "invalid_from_utf8", Warn;
    InvalidFromUtf8Unchecked = "invalid_from_utf8_unchecked", Deny;
    MutableTransmutes = "mutable_transmutes", Deny;
    DerefNullptr = "deref_nullptr", Deny;
    InvalidReferenceCasting = "invalid_reference_casting", Deny;
    /// [`super::textflow`].
    TextDirectionCodepointInComment = "text_direction_codepoint_in_comment", Deny;
    TextDirectionCodepointInLiteral = "text_direction_codepoint_in_literal", Deny;
    /// [`super::asmlabels`].
    NamedAsmLabels = "named_asm_labels", Deny;
    BinaryAsmLabels = "binary_asm_labels", Deny;
    /// Typing reports them, [`super::unsafeops`].
    NeverTypeFallbackFlowingIntoUnsafe = "never_type_fallback_flowing_into_unsafe", Deny;
    PatternsInFnsWithoutBody = "patterns_in_fns_without_body", Deny;
    InvalidTypeParamDefault = "invalid_type_param_default", Deny;
    /// [`super::variantnames`].
    BindingsWithVariantName = "bindings_with_variant_name", Deny;
    /// [`super::names`].
    ExplicitBuiltinCfgsInFlags = "explicit_builtin_cfgs_in_flags", Deny;
    /// [`super::forms`].
    DuplicateTools = "duplicate_tools", Deny;
    /// Expansion reports it, [`crate::expand`].
    IncompleteInclude = "incomplete_include", Deny;
    LegacyDeriveHelpers = "legacy_derive_helpers", Deny;
    MacroExpandedMacroExportsAccessedByAbsolutePaths =
        "macro_expanded_macro_exports_accessed_by_absolute_paths", Deny;
    OutOfScopeMacroCalls = "out_of_scope_macro_calls", Deny;
    PrivateMacroUse = "private_macro_use", Deny;
    /// [`super::unsafeops`].
    AmbiguousAssociatedItems = "ambiguous_associated_items", Deny;
    /// [`super::imports`].
    AmbiguousGlobImports = "ambiguous_glob_imports", Deny;
    ProcMacroDeriveResolutionFallback = "proc_macro_derive_resolution_fallback", Deny;
    PubUseOfPrivateExternCrate = "pub_use_of_private_extern_crate", Deny;
    /// [`super::targets`].
    UnusedDocComments = "unused_doc_comments", Warn;
}

impl Lint {
    /// The lint's bit in a set of lints.
    pub(super) fn bit(self) -> u128 {
        1 << self as u32
    }

    /// The lint's name in a forbid-weakening diagnostic.
    pub(super) fn display(self) -> &'static str {
        match self {
            Lint::UnreachablePatterns => "unreachable pattern",
            // The reference's unsafe-policy lint name.
            Lint::StaticMutRefs | Lint::UnsafeOpInUnsafeFn => "unsafe",
            Lint::InvalidAtomicOrdering => "atomic ordering",
            lint => lint.name(),
        }
    }
}

/// The lints a lint or group name covers.
pub(super) fn named(name: &str) -> &'static [Lint] {
    match name {
        "unused" => &[
            Lint::UnusedMustUse,
            Lint::UnusedAttributes,
            Lint::UnreachablePatterns,
            Lint::DeadCode,
            Lint::UnreachableCode,
            Lint::UnreachableCfgSelectPredicates,
            Lint::RepeatedReprs,
            Lint::UnusedDocComments,
            Lint::UnusedMut,
            Lint::UnusedParens,
            Lint::UnusedBraces,
        ],
        "unknown_or_malformed_diagnostic_attributes" => &[
            Lint::MisplacedDiagnosticAttributes,
            Lint::MalformedDiagnosticAttributes,
            Lint::MalformedDiagnosticFormatLiterals,
            Lint::UnknownDiagnosticAttributes,
        ],
        "future_incompatible" => &[
            Lint::ConflictingReprHints,
            Lint::VarargsWithoutPattern,
            Lint::LateBoundLifetimeArguments,
            Lint::NoLinkAttributes,
            Lint::CoherenceLeakCheck,
            Lint::MethodCallOnDivergingInferVar,
            Lint::UninhabitedStatic,
            Lint::UnstableImports,
            Lint::FloatLiteralF32Fallback,
            Lint::SemicolonInExpressionsFromNonLocalMacros,
            Lint::InvalidMacroExportArguments,
            Lint::IllFormedAttributeInput,
            Lint::PatternsInFnsWithoutBody,
            Lint::InvalidTypeParamDefault,
            Lint::PubUseOfPrivateExternCrate,
            Lint::LegacyDeriveHelpers,
            Lint::AmbiguousGlobImports,
            Lint::ProcMacroDeriveResolutionFallback,
            Lint::AmbiguousAssociatedItems,
            Lint::MacroExpandedMacroExportsAccessedByAbsolutePaths,
            Lint::OutOfScopeMacroCalls,
        ],
        "rust_2018_compatibility" => &[Lint::AnonymousParameters],
        // The reference's group of its edition-2021 lints, the or patterns
        // included (is an error at the crate root's `deny`).
        "rust_2021_compatibility" => &[
            Lint::Rust2021IncompatibleOrPatterns,
            Lint::EllipsisInclusiveRangePatterns,
            Lint::BareTraitObjects,
        ],
        "rust_2024_compatibility" => &[
            Lint::StaticMutRefs,
            Lint::UnsafeAttrOutsideUnsafe,
            Lint::UnsafeOpInUnsafeFn,
        ],
        "rust_2018_idioms" => &[Lint::BareTraitObjects, Lint::EllipsisInclusiveRangePatterns],
        "nonstandard_style" | "bad_style" => &[Lint::NonCamelCaseTypes],
        // The group `let_underscore` has no drop guards.
        "let_underscore" => &[Lint::LetUnderscoreLock],
        _ => match NAMES.iter().position(|&known| known == name) {
            Some(at) if LINTS[at] != Lint::UnsafePanicHandlers => &LINTS[at..at + 1],
            Some(_) => &[],
            // A lint's former name.
            None => match super::names::of(name) {
                Some(super::names::Name::Renamed(new)) => named(new),
                _ => &[],
            },
        },
    }
}
