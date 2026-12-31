//! The names a lint attribute may list, and the reports about others:
//! `unknown_lints` and `renamed_and_removed_lints` of rustc's
//! `LintLevelsBuilder`. A lint that this compiler does not have is known all
//! the same.

use super::commandline::CommandLine;
use super::{
    LINT_TOOLS, LResult, Level, Lint, LintError, LintPath, Linter, Refused, apply_element,
    elements, expect, is_paren, lint_path,
};
use crate::attr::{AttrInput, AttrKind};
use crate::lower::INPUT;
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::tree::Forest;
use Name::{Gated, Known, OfCrate, Removed, Renamed};

/// What a name stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Name {
    /// A lint or a group.
    Known,
    /// A lint whose level counts for the whole crate only.
    OfCrate,
    /// A lint of this feature.
    Gated(&'static str),
    /// The former name of this one.
    Renamed(&'static str),
    /// A lint that is no more.
    Removed,
}

/// The names of rustc's lints, sorted by byte.
// rust_tables: start
const NAMES: [(&str, Name); 367] = [
    ("aarch64_softfloat_neon", Known),
    ("abi_unsupported_vector_types", Removed),
    ("absolute_paths_not_starting_with_crate", Known),
    ("aligned_fields_in_packed", Known),
    ("ambiguous_associated_items", Known),
    ("ambiguous_derive_helpers", Known),
    ("ambiguous_glob_imported_traits", Known),
    ("ambiguous_glob_imports", Known),
    ("ambiguous_glob_reexports", Known),
    ("ambiguous_import_visibilities", Known),
    ("ambiguous_negative_literals", Known),
    ("ambiguous_panic_imports", Known),
    ("ambiguous_wide_pointer_comparisons", Known),
    ("anonymous_parameters", Known),
    ("arithmetic_overflow", Known),
    ("array_into_iter", Known),
    ("asm_sub_register", Known),
    ("async_fn_in_trait", Known),
    ("async_idents", Renamed("keyword_idents_2018")),
    ("bad_asm_style", Known),
    ("bad_repr", Removed),
    ("bad_style", Known),
    ("bare_trait_object", Renamed("bare_trait_objects")),
    ("bare_trait_objects", Known),
    ("binary_asm_labels", Known),
    ("bindings_with_variant_name", Known),
    ("box_pointers", Removed),
    ("boxed_slice_into_iter", Known),
    ("break_with_label_and_loop", Known),
    ("broken_intra_doc_links", Known),
    ("byte_slice_in_packed_struct_with_derive", Removed),
    ("c_void_returns", Known),
    ("cenum_impl_drop_cast", Removed),
    ("clashing_extern_declarations", Known),
    ("closure_returning_async_block", Known),
    ("coerce_never", Removed),
    ("coherence_leak_check", Known),
    ("coinductive_overlap_in_coherence", Removed),
    ("conflicting_repr_hints", Known),
    ("confusable_idents", OfCrate),
    ("const_err", Removed),
    ("const_eval_mutable_ptr_in_final_value", Removed),
    ("const_evaluatable_unchecked", Known),
    ("const_item_interior_mutations", Known),
    ("const_item_mutation", Known),
    ("const_patterns_without_partial_eq", Removed),
    ("dangerous_implicit_autorefs", Known),
    ("dangling_pointers_from_locals", Known),
    ("dangling_pointers_from_temporaries", Known),
    ("dead_code", Known),
    ("dead_code_pub_in_binary", OfCrate),
    (
        "default_overrides_default_fields",
        Gated("default_field_values"),
    ),
    ("dependency_on_unit_never_type_fallback", Removed),
    ("deprecated", Known),
    ("deprecated_attr", Removed),
    ("deprecated_cfg_attr_crate_type_name", Removed),
    ("deprecated_in_future", Known),
    ("deprecated_llvm_intrinsic", Gated("link_llvm_intrinsics")),
    ("deprecated_safe", Known),
    ("deprecated_safe_2024", Known),
    ("deprecated_where_clause_location", Known),
    ("deref_into_dyn_supertrait", Known),
    ("deref_nullptr", Known),
    (
        "disjoint_capture_migration",
        Renamed("rust_2021_incompatible_closure_captures"),
    ),
    ("double_negations", Known),
    ("drop_bounds", Known),
    ("drop_with_repr_extern", Removed),
    ("dropping_copy_types", Known),
    ("dropping_references", Known),
    ("duplicate_features", Known),
    ("duplicate_macro_attributes", Known),
    ("duplicate_macro_exports", Removed),
    ("duplicate_matcher_binding_name", Removed),
    ("duplicate_tools", Gated("register_tool")),
    ("dyn_drop", Known),
    ("edition_2024_expr_fragment_specifier", Known),
    (
        "elided_lifetime_in_path",
        Renamed("elided_lifetimes_in_paths"),
    ),
    ("elided_lifetimes_in_associated_constant", Known),
    ("elided_lifetimes_in_paths", Known),
    (
        "elided_named_lifetimes",
        Renamed("mismatched_lifetime_syntaxes"),
    ),
    ("ellipsis_inclusive_range_patterns", Known),
    ("enum_intrinsics_non_enums", Known),
    ("exceeding_bitshifts", Renamed("arithmetic_overflow")),
    ("explicit_builtin_cfgs_in_flags", Known),
    ("explicit_outlives_requirements", Known),
    ("exported_private_dependencies", Known),
    ("extra_requirement_in_impl", Removed),
    ("fat_ptr_transmutes", Removed),
    ("ffi_unwind_calls", Known),
    ("float_literal_f32_fallback", Known),
    ("for_loops_over_fallibles", Known),
    ("forbidden_lint_groups", Known),
    ("forgetting_copy_types", Known),
    ("forgetting_references", Known),
    ("function_casts_as_integer", Known),
    ("function_item_references", Known),
    ("future_incompatible", Known),
    (
        "fuzzy_provenance_casts",
        Renamed("implicit_provenance_casts"),
    ),
    ("hidden_glob_reexports", Known),
    ("hr_lifetime_in_assoc_type", Removed),
    ("if_let_rescope", Known),
    ("ill_formed_attribute_input", Known),
    ("illegal_floating_point_constant_pattern", Removed),
    ("illegal_floating_point_literal_pattern", Removed),
    ("illegal_struct_or_enum_constant_pattern", Removed),
    ("impl_trait_overcaptures", Known),
    ("impl_trait_redundant_captures", Known),
    (
        "implicit_provenance_casts",
        Gated("strict_provenance_lints"),
    ),
    ("implied_bounds_entailment", Removed),
    ("improper_ctypes", Known),
    ("improper_ctypes_definitions", Known),
    ("improper_gpu_kernel_arg", Known),
    ("inaccessible_extern_crate", Removed),
    ("incoherent_fundamental_impls", Removed),
    ("incomplete_features", Known),
    ("incomplete_include", Known),
    ("indirect_structural_match", Removed),
    ("ineffective_unstable_reexports", Gated("staged_api")),
    ("ineffective_unstable_trait_impl", Known),
    ("inline_always_mismatching_target_features", Removed),
    ("inline_no_sanitize", Known),
    ("integer_to_ptr_transmutes", Known),
    ("internal_eq_trait_method_impls", Known),
    ("internal_features", Known),
    ("intra_doc_link_resolution_failure", Removed),
    ("invalid_alignment", Removed),
    ("invalid_atomic_ordering", Known),
    ("invalid_codeblock_attributes", Known),
    ("invalid_doc_attributes", Known),
    ("invalid_from_utf8", Known),
    ("invalid_from_utf8_unchecked", Known),
    ("invalid_html_tags", Known),
    ("invalid_macro_export_arguments", Known),
    ("invalid_nan_comparisons", Known),
    ("invalid_null_arguments", Known),
    ("invalid_reference_casting", Known),
    ("invalid_runtime_symbol_definitions", Known),
    ("invalid_type_param_default", Known),
    ("invalid_value", Known),
    ("irrefutable_let_patterns", Known),
    ("keyword_idents", Known),
    ("keyword_idents_2018", Known),
    ("keyword_idents_2024", Known),
    ("large_assignments", Known),
    ("late_bound_lifetime_arguments", Known),
    ("legacy_constructor_visibility", Removed),
    ("legacy_derive_helpers", Known),
    ("legacy_directory_ownership", Removed),
    ("legacy_imports", Removed),
    ("let_underscore", Known),
    ("let_underscore_drop", Known),
    ("let_underscore_drop_guard", Known),
    ("let_underscore_lock", Known),
    ("lifetime_underscore", Removed),
    ("linker_info", OfCrate),
    ("linker_messages", OfCrate),
    ("long_running_const_eval", Known),
    (
        "lossy_provenance_casts",
        Renamed("implicit_provenance_casts"),
    ),
    (
        "macro_expanded_macro_exports_accessed_by_absolute_paths",
        Known,
    ),
    ("macro_use_extern_crate", Known),
    ("malformed_diagnostic_attributes", Known),
    ("malformed_diagnostic_filters", Gated("rustc_attrs")),
    ("malformed_diagnostic_format_literals", Known),
    ("map_unit_fn", Known),
    ("meta_variable_misuse", Known),
    ("method_call_on_diverging_infer_var", Known),
    ("mismatched_lifetime_syntaxes", Known),
    ("misplaced_diagnostic_attributes", Known),
    ("missing_abi", Known),
    ("missing_copy_implementations", Known),
    ("missing_crate_level_docs", Known),
    ("missing_debug_implementations", Known),
    ("missing_doc_code_examples", Known),
    ("missing_docs", Known),
    ("missing_fragment_specifier", Removed),
    ("missing_gpu_kernel_export_name", Known),
    ("missing_unsafe_on_extern", Known),
    ("mixed_script_confusables", OfCrate),
    (
        "multiple_supertrait_upcastable",
        Gated("multiple_supertrait_upcastable"),
    ),
    ("must_not_suspend", Gated("must_not_suspend")),
    ("mutable_borrow_reservation_conflict", Removed),
    ("mutable_transmutes", Known),
    ("named_arguments_used_positionally", Known),
    ("named_asm_labels", Known),
    ("negate_unsigned", Removed),
    ("nested_impl_trait", Removed),
    ("never_type_fallback_flowing_into_unsafe", Known),
    ("no_link_attributes", Known),
    ("no_mangle_const_items", Known),
    ("no_mangle_generic_items", Removed),
    ("non_ascii_idents", OfCrate),
    ("non_autolinks", Known),
    ("non_camel_case_types", Known),
    ("non_contiguous_range_endpoints", Known),
    (
        "non_exhaustive_omitted_patterns",
        Gated("non_exhaustive_omitted_patterns_lint"),
    ),
    ("non_fmt_panic", Renamed("non_fmt_panics")),
    ("non_fmt_panics", Known),
    ("non_local_definitions", Known),
    ("non_shorthand_field_patterns", Known),
    ("non_snake_case", Known),
    ("non_upper_case_globals", Known),
    ("nonstandard_style", Known),
    ("nontrivial_structural_match", Removed),
    ("noop_method_call", Known),
    ("opaque_hidden_inferred_bound", Known),
    (
        "or_patterns_back_compat",
        Renamed("rust_2021_incompatible_or_patterns"),
    ),
    ("out_of_scope_macro_calls", Known),
    ("overflowing_literals", Known),
    ("overlapping_inherent_impls", Removed),
    (
        "overlapping_patterns",
        Renamed("overlapping_range_endpoints"),
    ),
    ("overlapping_range_endpoints", Known),
    ("parenthesized_params_in_types_and_modules", Removed),
    ("partial_stack_protector", Known),
    ("path_statements", Known),
    ("patterns_in_fns_without_body", Known),
    ("plugin_as_library", Removed),
    ("pointer_structural_match", Removed),
    ("private_bounds", Known),
    ("private_doc_tests", Known),
    ("private_in_public", Removed),
    ("private_interfaces", Known),
    ("private_macro_use", Known),
    ("private_intra_doc_links", Known),
    ("private_no_mangle_fns", Removed),
    ("private_no_mangle_statics", Removed),
    ("proc_macro_derive_resolution_fallback", Known),
    ("ptr_cast_add_auto_to_object", Removed),
    ("ptr_to_integer_transmute_in_consts", Known),
    ("pub_use_of_private_extern_crate", Known),
    ("raw_borrows_via_references", Known),
    ("raw_pointer_derive", Removed),
    ("raw_pointer_deriving", Removed),
    ("recursion_depth_exceeding_limit", Known),
    ("redundant_imports", Known),
    ("redundant_lifetimes", Known),
    ("redundant_semicolon", Renamed("redundant_semicolons")),
    ("redundant_semicolons", Known),
    ("refining_impl_trait", Known),
    ("refining_impl_trait_internal", Known),
    ("refining_impl_trait_reachable", Known),
    ("renamed_and_removed_lints", Known),
    ("repeated_reprs", Known),
    ("repr_c_enums_larger_than_int", Known),
    ("repr_transparent_external_private_fields", Removed),
    ("repr_transparent_non_zst_fields", Removed),
    ("resolve_trait_on_defaulted_unit", Removed),
    (
        "resolving_to_items_shadowing_supertrait_items",
        Gated("supertrait_item_shadowing"),
    ),
    ("rtsan_nonblocking_async", Known),
    ("rust_2018_compatibility", Known),
    ("rust_2018_idioms", Known),
    ("rust_2021_compatibility", Known),
    ("rust_2021_incompatible_closure_captures", Known),
    ("rust_2021_incompatible_or_patterns", Known),
    ("rust_2021_prefixes_incompatible_syntax", Known),
    ("rust_2021_prelude_collisions", Known),
    ("rust_2024_compatibility", Known),
    ("rust_2024_guarded_string_incompatible_syntax", Known),
    ("rust_2024_incompatible_pat", Known),
    ("rust_2024_prelude_collisions", Known),
    ("rustdoc", Removed),
    ("safe_extern_statics", Removed),
    ("safe_packed_borrows", Removed),
    ("self_constructor_from_outer_item", Known),
    ("semicolon_in_expressions_from_macros", Known),
    ("semicolon_in_expressions_from_non_local_macros", Known),
    (
        "shadowing_supertrait_items",
        Gated("supertrait_item_shadowing"),
    ),
    ("single_use_lifetime", Renamed("single_use_lifetimes")),
    ("single_use_lifetimes", Known),
    ("soft_unstable", Removed),
    ("special_module_name", Known),
    ("stable_features", Known),
    ("static_mut_ref", Renamed("static_mut_refs")),
    ("static_mut_refs", Known),
    ("super_or_self_in_global_path", Removed),
    ("suspicious_auto_trait_impls", Removed),
    ("suspicious_double_ref_op", Known),
    ("suspicious_runtime_symbol_definitions", Known),
    ("tail_call_track_caller", Gated("explicit_tail_calls")),
    ("tail_expr_drop_order", Known),
    (
        "temporary_cstring_as_ptr",
        Renamed("dangling_pointers_from_temporaries"),
    ),
    ("test_unstable_lint", Gated("test_unstable_lint")),
    ("text_direction_codepoint_in_comment", OfCrate),
    ("text_direction_codepoint_in_literal", OfCrate),
    ("transmute_from_fn_item_types", Removed),
    ("trivial_bounds", Known),
    ("trivial_casts", Known),
    ("trivial_numeric_casts", Known),
    ("type_alias_bounds", Known),
    ("tyvar_behind_raw_pointer", Known),
    ("unaligned_references", Removed),
    ("uncommon_codepoints", OfCrate),
    ("unconditional_panic", Known),
    ("unconditional_recursion", Known),
    ("uncovered_param_in_projection", Known),
    ("undefined_naked_function_abi", Removed),
    ("undropped_manually_drops", Known),
    (
        "unevaluated_default_field_value",
        Gated("default_field_values"),
    ),
    ("unexpected_cfgs", Known),
    ("unfulfilled_lint_expectations", Known),
    ("ungated_async_fn_track_caller", Known),
    ("uninhabited_static", Known),
    ("unit_bindings", Known),
    ("unknown_crate_types", OfCrate),
    ("unknown_diagnostic_attributes", Known),
    ("unknown_features", Removed),
    ("unknown_lints", Known),
    ("unknown_or_malformed_diagnostic_attributes", Known),
    (
        "unmarked_unchecked_type_aliases",
        Gated("marked_unchecked_type_aliases"),
    ),
    ("unnameable_test_items", Known),
    ("unnameable_types", Known),
    ("unnecessary_transmutes", Known),
    ("unpredictable_function_pointer_comparisons", Known),
    (
        "unqualified_local_imports",
        Gated("unqualified_local_imports"),
    ),
    ("unreachable_cfg_select_predicates", Known),
    ("unreachable_code", Known),
    ("unreachable_patterns", Known),
    ("unreachable_pub", Known),
    ("unsafe_attr_outside_unsafe", Known),
    ("unsafe_code", Known),
    ("unsafe_op_in_unsafe_fn", Known),
    ("unsigned_negation", Removed),
    ("unstable_features", Known),
    ("unstable_imports", Known),
    (
        "unstable_name_collision",
        Renamed("unstable_name_collisions"),
    ),
    ("unstable_name_collisions", Known),
    ("unstable_syntax_pre_expansion", Known),
    ("unsupported_calling_conventions", Known),
    ("unsupported_fn_ptr_calling_conventions", Removed),
    ("unsupported_naked_functions", Removed),
    ("unused", Known),
    ("unused_allocation", Known),
    ("unused_assignments", Known),
    ("unused_associated_type_bounds", Known),
    ("unused_attributes", Known),
    ("unused_braces", Known),
    ("unused_comparisons", Known),
    ("unused_crate_dependencies", OfCrate),
    ("unused_doc_comment", Renamed("unused_doc_comments")),
    ("unused_doc_comments", Known),
    ("unused_extern_crates", Known),
    ("unused_features", Known),
    ("unused_import_braces", Known),
    ("unused_imports", Known),
    ("unused_labels", Known),
    ("unused_lifetimes", Known),
    ("unused_macro_rules", Known),
    ("unused_macros", Known),
    ("unused_must_use", Known),
    ("unused_mut", Known),
    ("unused_parens", Known),
    ("unused_qualifications", Known),
    ("unused_results", Known),
    ("unused_tuple_struct_fields", Renamed("dead_code")),
    ("unused_unsafe", Known),
    ("unused_variables", Known),
    ("unused_visibilities", Known),
    ("useless_deprecated", Known),
    ("useless_ptr_null_checks", Known),
    ("uses_power_alignment", Known),
    ("varargs_without_pattern", Known),
    ("variant_size_differences", Known),
    ("warnings", Known),
    ("wasm_c_abi", Removed),
    ("where_clauses_object_safety", Removed),
    ("while_true", Known),
    ("writes_through_immutable_pointer", Removed),
    ("x86_softfloat_sse", Known),
];
// rust_tables: end

/// What `name` stands for.
pub(super) fn of(name: &str) -> Option<Name> {
    let at = NAMES
        .binary_search_by(|(known, _)| (*known).cmp(name))
        .ok()?;
    Some(NAMES[at].1)
}

/// Whether list `group` of a lint attribute has a name that [`check`] may
/// report.
pub(super) fn suspects(forest: &Forest, src: &str, group: u32) -> bool {
    elements(forest, group).any(|element| {
        matches!(lint_path(forest, src, element),
            Some(LintPath::Name(name)) if of(name) != Some(Known))
    })
}

/// Reports the names that are no lint's in the lint attributes of node
/// `owner` of unit `file`, each at the levels that the names before it
/// leave.
pub(super) fn check(linter: &mut Linter<'_>, file: u32, owner: NodeId) -> LResult<()> {
    let k = linter.k;
    let source = &k.files[file as usize];
    let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
    let krate = k.crate_of_file(file);
    let of_crate =
        owner == source.ast.root() && file == k.modules[k.root_of_crate(krate) as usize].file;
    let state = &linter.expanded.state;
    let around = match state.link_of(file, owner) {
        NONE => state.link_around(k, file, source.ast.node(owner).span.lo),
        link => state.lint_links(link)[0].parent,
    };
    let mut levels = match around {
        NONE if of_crate => linter.base_levels(krate),
        NONE => linter.levels(k.root_def)?,
        link => linter.chain_levels(link),
    };
    let mut touched = Vec::new();
    let mut idle = None;
    for effect in linter.node_attrs(file, owner)?.iter() {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let word = item.path.word(forest, src);
        let (Some((word, level)), AttrInput::Group(group)) = (
            word.and_then(|word| Some((word, Level::from_attr(word)?))),
            item.input,
        ) else {
            continue;
        };
        if !is_paren(forest, group) {
            continue;
        }
        for element in elements(forest, group) {
            let at = forest.offset(element.start);
            if let Some(LintPath::Name(name)) = lint_path(forest, src, element) {
                let stands = of(name);
                if stands == Some(OfCrate) && !of_crate {
                    idle.get_or_insert((at, word, name));
                }
                if let Some((lint, message)) = report(linter, file, name, stands) {
                    linter.report(&levels, lint, LintError::new(file, at, message))?;
                }
            }
            let mut sink = expect::Sink {
                at: &linter.expectation_at,
                frames: &mut linter.frames,
                touched: &mut touched,
            };
            let tools = &linter.expanded.state.config.tools;
            let place = (forest, src, file, tools);
            let sink = Some(&mut sink);
            match apply_element(&mut levels, place, (level, at), element, sink) {
                Err(Refused::Form(error)) => return Err(error),
                // (The levels report a weakened `forbid`.)
                Err(Refused::Forbidden(_)) | Ok(_) => {}
            }
        }
    }
    linter.settle_expectations(&touched, &levels);
    match idle {
        Some((at, word, name)) => {
            let message = format!("{word}({name}) is ignored unless specified at crate level");
            let error = LintError::new(file, at, message);
            linter.report(&levels, Lint::UnusedAttributes, error)
        }
        None => Ok(()),
    }
}

/// Reports the names that are no lint's in the options of a rustc command
/// line, each at the levels that the options before it set; then the options
/// of `--cfg` that the compiler decides.
pub(super) fn check_options(linter: &mut Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let Some(session) = &linter.expanded.state.config.session else {
        return Ok(());
    };
    let options = &session.lints;
    let tools = &linter.expanded.state.config.tools;
    let file = k.modules[k.root_of_crate(session.krate) as usize].file;
    for (at, (level, forced, name)) in options.specs.iter().enumerate() {
        let name = name.replace('-', "_");
        let (lint, message) = match name.split_once("::") {
            Some((tool, _)) if LINT_TOOLS.contains(&tool) || tools.lints(tool) => continue,
            Some((tool, _)) => (None, format!("unknown lint tool: `{tool}`")),
            None => match report(linter, file, &name, of(&name)) {
                Some((lint, message)) => (Some(lint), message),
                None => continue,
            },
        };
        let option = match (level, forced) {
            (_, true) => "--force-warn",
            (Level::Allow, _) => "-A",
            (Level::Deny, _) => "-D",
            (Level::Forbid, _) => "-F",
            _ => "-W",
        };
        let message = format!("{message}, requested on the command line with `{option} {name}`");
        let error = LintError::new(INPUT, 0, message);
        let Some(lint) = lint else {
            return Err(error);
        };
        let before = CommandLine {
            specs: options.specs[..at].to_vec(),
            ..options.clone()
        };
        linter.report(&before.base(k.edition_of(file)), lint, error)?;
    }
    if !options.controlled.is_empty() {
        let levels = linter.levels(k.root_def)?;
        for (option, decided) in &options.controlled {
            let message = format!(
                "unexpected `--cfg {option}` flag; the option is only supposed to be controlled \
                 by `{decided}`"
            );
            let error = LintError::new(INPUT, 0, message);
            linter.report(&levels, Lint::ExplicitBuiltinCfgsInFlags, error)?;
        }
    }
    Ok(())
}

/// The report about `name`, which stands for `stands`, in unit `file`.
fn report(
    linter: &Linter<'_>,
    file: u32,
    name: &str,
    stands: Option<Name>,
) -> Option<(Lint, String)> {
    Some(match stands {
        Some(Known | OfCrate) => return None,
        Some(Gated(feature)) if linter.requests(file, feature) => return None,
        Some(Gated(_)) | None => (Lint::UnknownLints, format!("unknown lint: `{name}`")),
        Some(Renamed(new)) => (
            Lint::RenamedAndRemovedLints,
            format!("lint `{name}` has been renamed to `{new}`"),
        ),
        Some(Removed) => (
            Lint::RenamedAndRemovedLints,
            format!("lint `{name}` has been removed"),
        ),
    })
}
