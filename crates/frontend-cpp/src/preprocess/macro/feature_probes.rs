use super::source_language_h::CEdition;

/// The language modes used by the hosted feature probes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeatureModes {
    pub exceptions: bool,
    pub rtti: bool,
    /// Type data in Microsoft vftables, for a unit that has `rtti`.
    pub rtti_data: bool,
    /// `-fexternc-nounwind`: functions with C language linkage do not throw.
    pub externc_nounwind: bool,
    pub language: u8,
    pub pedantic_errors: bool,
    /// Microsoft's keywords, literal suffixes and preprocessor rules.
    pub microsoft: bool,
    pub c_edition: CEdition,
}

impl Default for FeatureModes {
    fn default() -> Self {
        Self {
            exceptions: true,
            rtti: true,
            rtti_data: true,
            externc_nounwind: false,
            language: 11,
            pedantic_errors: false,
            microsoft: false,
            c_edition: CEdition::C17,
        }
    }
}

pub use super::feature_probes_cpp::{
    IsLanguageFeatureMacro, IsProvidedFeature, LanguageFeatureMacros,
};
