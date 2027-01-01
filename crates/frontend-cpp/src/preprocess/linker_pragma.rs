//! Microsoft's `#pragma comment` and `#pragma detect_mismatch`, which a COFF
//! object states for the linker in its `.drectve` section, and the pragmas
//! `data_seg`, `const_seg` and `bss_seg`.

use super::macro_expander_h::ExpansionFailure;
use super::pp_token_h::{PPTokenKind, StablePPToken};
use super::preprocessor_directives_cpp::{DecodeOrdinaryString, IsPunctuatorToken};
use super::token_kind_h::TokenKind;
use crate::compat::byte_string::ByteString;

/// Whether `#pragma name` is one for the linker.
pub(super) fn linker_pragma_name(name: &[u8]) -> bool {
    name == b"comment" || name == b"detect_mismatch" || segment_pragma_name(name)
}

/// A pragma that moves the data defined after it into another section.
fn segment_pragma_name(name: &[u8]) -> bool {
    segment_kind(name).is_some()
}

/// Indices of `SegmentChange::sections`.
pub const DATA_SEGMENT: usize = 0;
pub const CONST_SEGMENT: usize = 1;
pub const BSS_SEGMENT: usize = 2;

fn segment_kind(name: &[u8]) -> Option<usize> {
    match name {
        b"data_seg" => Some(DATA_SEGMENT),
        b"const_seg" => Some(CONST_SEGMENT),
        b"bss_seg" => Some(BSS_SEGMENT),
        _ => None,
    }
}

/// The sections of data defined from `location` on; an empty name is the
/// default one.
#[derive(Clone, Default)]
pub struct SegmentChange {
    pub location: u32,
    pub sections: [Vec<u8>; 3],
}

/// The state of the segment pragmas of a unit.
#[derive(Default)]
pub struct Segments {
    /// In the order of the unit's locations.
    pub changes: Vec<SegmentChange>,
    /// What each kind's `push` saved, under its identifier.
    saved: [Vec<(Vec<u8>, Vec<u8>)>; 3],
}

impl Segments {
    /// `([push|pop [, identifier]] [, "section" [, "class"]])`, or `()`.
    fn apply(
        &mut self,
        kind: usize,
        operands: &[StablePPToken<'_>],
        location: u32,
    ) -> Result<(), ExpansionFailure> {
        let (mut push, mut pop) = (false, false);
        let mut identifier: &[u8] = b"";
        let mut section = None;
        for (at, token) in operands.iter().enumerate() {
            if IsPunctuatorToken(token, TokenKind::OP_COMMA) {
                continue;
            }
            if token.kind() == PPTokenKind::Identifier {
                match token.spelling() {
                    b"push" if at == 0 => push = true,
                    b"pop" if at == 0 => pop = true,
                    other => identifier = other,
                }
            } else if section.is_none() {
                let mut text = ByteString::new();
                if !DecodeOrdinaryString(token, &mut text)? {
                    return Ok(());
                }
                section = Some(text.as_bytes().to_vec());
            }
        }
        let mut next = self.changes.last().cloned().unwrap_or_default();
        next.location = location;
        let current = &mut next.sections[kind];
        let saved = &mut self.saved[kind];
        if push {
            saved.push((identifier.to_vec(), current.clone()));
        } else if pop {
            // With an identifier, back to the push that has it.
            let at = if identifier.is_empty() {
                saved.len().checked_sub(1)
            } else {
                saved.iter().rposition(|(name, _)| name == identifier)
            };
            if let Some(at) = at {
                current.clone_from(&saved[at].1);
                saved.truncate(at);
            }
        } else if section.is_none() {
            current.clear();
        }
        if let Some(section) = section {
            *current = section;
        }
        self.changes.push(next);
        Ok(())
    }
}

/// Adds to `options` what the pragma `name` with `operands` asks of the linker.
/// A form that names nothing for it, such as `comment(compiler)`, adds nothing.
pub(super) fn add_linker_pragma(
    name: &[u8],
    operands: &[StablePPToken<'_>],
    options: &mut Vec<u8>,
    segments: &mut Segments,
    location: u32,
) -> Result<(), ExpansionFailure> {
    let [open, inner @ .., close] = operands else {
        return Ok(());
    };
    if !IsPunctuatorToken(open, TokenKind::OP_LPAREN)
        || !IsPunctuatorToken(close, TokenKind::OP_RPAREN)
    {
        return Ok(());
    }
    if let Some(kind) = segment_kind(name) {
        return segments.apply(kind, inner, location);
    }
    // The strings between the commas, adjacent ones joined.
    let mut parts: Vec<Vec<u8>> = vec![Vec::new()];
    let mut kind: &[u8] = b"";
    for (at, token) in inner.iter().enumerate() {
        if IsPunctuatorToken(token, TokenKind::OP_COMMA) {
            parts.push(Vec::new());
        } else if token.kind() == PPTokenKind::Identifier && at == 0 {
            kind = token.spelling();
        } else {
            let mut text = ByteString::new();
            if !DecodeOrdinaryString(token, &mut text)? {
                return Ok(());
            }
            let part = parts.last_mut().expect("a part to add to");
            part.extend_from_slice(text.as_bytes());
        }
    }
    match (name, kind, parts.as_slice()) {
        (b"detect_mismatch", b"", [key, value]) => {
            options.extend_from_slice(b" /FAILIFMISMATCH:\"");
            options.extend_from_slice(key);
            options.push(b'=');
            options.extend_from_slice(value);
            options.push(b'"');
        }
        (b"comment", b"lib", [_, library]) => add_default_library(library, options),
        (b"comment", b"linker", [_, option]) => {
            options.push(b' ');
            options.extend_from_slice(option);
        }
        _ => {}
    }
    Ok(())
}

fn add_default_library(library: &[u8], options: &mut Vec<u8>) {
    if library.is_empty() {
        return;
    }
    let quote = library.contains(&b' ');
    options.extend_from_slice(b" /DEFAULTLIB:");
    if quote {
        options.push(b'"');
    }
    options.extend_from_slice(library);
    let file = library
        .rsplit(|&byte| byte == b'/' || byte == b'\\')
        .next()
        .unwrap_or(library);
    if !file.contains(&b'.') {
        options.extend_from_slice(b".lib");
    }
    if quote {
        options.push(b'"');
    }
}
