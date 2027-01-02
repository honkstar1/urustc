use crate::compat::byte_string::ByteString;

pub use super::make_dependencies_cpp::{
    quote_make_name, write_make_rule, write_source_dependencies,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    None,
    Only,
    SideFile,
}

pub struct MakeDependencies {
    pub mode: Mode,
    pub include_system: bool,
    pub phony: bool,
    pub targets: Vec<ByteString>,
    pub file: ByteString,
    /// The rule is written as clang-cl writes it.
    pub msvc_driver: bool,
    /// The file of `/sourceDependencies`, or empty.
    pub json: ByteString,
}

impl MakeDependencies {
    /// Whether a compile writes dependencies beside its output.
    pub fn beside_output(&self) -> bool {
        self.mode == Mode::SideFile || !self.json.as_bytes().is_empty()
    }

    /// `/sourceDependencies` names every header.
    pub fn system_headers(&self) -> bool {
        self.include_system || !self.json.as_bytes().is_empty()
    }
}

impl Default for MakeDependencies {
    fn default() -> Self {
        Self {
            mode: Mode::None,
            include_system: false,
            phony: false,
            file: ByteString::new(),
            targets: Vec::new(),
            msvc_driver: false,
            json: ByteString::new(),
        }
    }
}
