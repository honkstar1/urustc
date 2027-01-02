//! `debug_unit`, `debug_space` and `debug_function`.

use super::lowir_debug_info_h::{DebugFunctionName, DebugNames, DebugSpace};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::SymbolKind;
use super::lowir_records_h::kNoId;
use super::lowir_text_lexer_h::TokenKind;
use super::lowir_text_parser_cpp::ParseResult;
use super::lowir_text_parser_h::Parse;
use crate::compat::owned::Owned;
use crate::compat::vector;

impl Parse<'_> {
    fn debug_names(&mut self) -> ParseResult<&mut DebugNames> {
        if self.program.debug_names.is_null() {
            let names = Owned::try_new_with(DebugNames::new)?;
            self.program.debug_names.reset(Some(names));
        }
        Ok(self.program.debug_names.get_mut().expect("just made"))
    }
    fn quoted_debug_name(&mut self) -> ParseResult<NameId> {
        if !self.at(TokenKind::String) {
            return self.fail(b"expected quoted debug name");
        }
        let name = self.token().name;
        self.advance()?;
        Ok(name)
    }
    pub(super) fn parse_debug_unit(&mut self) -> ParseResult<()> {
        let language = self.parse_small_integer(b"debug language")?;
        if !(1..=0xffff).contains(&language) {
            return self.fail(b"debug language is out of range");
        }
        let source = self.quoted_debug_name()?;
        let producer = self.quoted_debug_name()?;
        let directory = self.quoted_debug_name()?;
        let mut main = kNoId;
        if self.at(TokenKind::Global) {
            let name = self.expect_name(TokenKind::Global, b"debug main function")?;
            main = self.reference_symbol(name)?;
        }
        let names = self.debug_names()?;
        if names.language == 0 {
            (names.language, names.source) = (language as u32, source);
            (names.producer, names.directory) = (producer, directory);
        }
        if names.main == kNoId {
            names.main = main;
        }
        Ok(())
    }
    pub(super) fn parse_debug_space(&mut self) -> ParseResult<()> {
        let base = self.parser.space_base_;
        let id = self.parse_small_integer(b"debug space id")?;
        let known = self.debug_names()?.spaces.len() as i64;
        if id <= 0 || id + i64::from(base) != known {
            return self.fail(b"debug space ids must be consecutive from one");
        }
        let parent = self.parse_small_integer(b"debug parent space")?;
        if parent < 0 || parent >= id {
            return self.fail(b"debug space parent must precede child");
        }
        let name = self.quoted_debug_name()?;
        let parent = if parent == 0 { 0 } else { parent as u32 + base };
        let space = DebugSpace { parent, name };
        vector::push(&mut self.debug_names()?.spaces, space)?;
        Ok(())
    }
    pub(super) fn parse_debug_function(&mut self) -> ParseResult<()> {
        let base = self.parser.space_base_;
        let name = self.expect_name(TokenKind::Global, b"debug function")?;
        let function = self.reference_symbol(name)? as usize;
        let space = self.parse_small_integer(b"debug function space")?;
        let known = self.debug_names()?.spaces.len() as i64;
        if space < 0 || (space != 0 && space + i64::from(base) >= known) {
            return self.fail(b"undefined debug space");
        }
        let space = if space == 0 { 0 } else { space as u32 + base };
        let name = self.quoted_debug_name()?;
        let mut method = 0;
        if self.at(TokenKind::Number) {
            method = self.parse_small_integer(b"debug method")?;
            if method <= 0 || method + i64::from(self.parser.debug_base_) >= i64::from(u32::MAX) {
                return self.fail(b"debug method is out of range");
            }
            method += i64::from(self.parser.debug_base_);
        }
        let method = method as u32;
        let functions = &mut self.debug_names()?.functions;
        if functions.len() <= function {
            vector::resize_default(functions, function + 1)?;
        }
        functions[function] = DebugFunctionName {
            name,
            space,
            method,
        };
        Ok(())
    }
}

impl super::lowir_text_parser_h::Parser {
    /// The first symbol with a debug name that is no function of the program.
    pub(super) fn misnamed(program: &super::lowir_program_h::Program) -> Option<u32> {
        let names = program.debug_names.get()?;
        let named = names.functions.iter().zip(0u32..);
        let kind = |id: u32| program.symbols[id as usize].kind;
        named
            .filter(|(function, _)| function.name != 0)
            .map(|(_, id)| id)
            .chain((names.main != kNoId).then_some(names.main))
            .find(|&id| kind(id) != SymbolKind::FunctionDefinition)
    }
}
