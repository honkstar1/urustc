//! Reuse ordinary, unexpanded source tokens across C++ inputs. Each inclusion
//! still opens its own source, runs the directives and interns identifiers in
//! its own table. No locations, macro bindings or arena handles cross inputs.
use crate::pp_lexer_h::{DirectiveContext, PPLexer, PPLexerOptions};
use crate::pp_token_h::{LexedPPToken, PPTokenKind};
use crate::source_buffer_h::{SourceBuffer, SourceFailure};
use crate::source_files_h::{FileIdentity, FixedState};
use crate::translation_reader_h::SourceChar;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Copy)]
struct Word {
    start: u32,
    begin: u32,
    end: u32,
    kind: PPTokenKind,
    punctuator: u8,
    spelling: u8,
    space: u8,
}

#[derive(Default)]
pub struct HeaderCache(Mutex<Headers>);

#[derive(Default)]
struct Headers {
    files: HashMap<(u64, u64), Entry, FixedState>,
    reserved: usize,
    #[cfg(test)]
    fail_reservation: bool,
}

struct Entry {
    image: Vec<u8>,
    mode: [u8; 17],
    words: Arc<OnceLock<Vec<Word>>>,
}

pub(crate) struct Cursor {
    words: Arc<OnceLock<Vec<Word>>>,
    recording: Option<Vec<Word>>,
    next: usize,
}

impl HeaderCache {
    fn open(
        &self,
        id: &FileIdentity,
        source: &SourceBuffer,
        opt: &PPLexerOptions<'_>,
    ) -> Option<Box<Cursor>> {
        let data = source.data();
        let tr = source.translation();
        let mode = [
            opt.cxx_edition,
            opt.c_edition as u8,
            opt.line_comments as u8,
            opt.unicode_literal_prefixes as u8,
            opt.digraphs as u8,
            opt.binary_exponents as u8,
            opt.digit_separators as u8,
            opt.conditional_escapes as u8,
            opt.gnu_escapes as u8,
            opt.dollar_identifiers as u8,
            opt.keyword_macros as u8,
            opt.legacy_comment_bytes as u8,
            opt.lone_quotes as u8,
            opt.crlf_splices as u8,
            tr.trigraphs as u8,
            tr.c_line_endings as u8,
            tr.spaced_splices as u8,
        ];
        let key = (id.device, id.inode);
        let mut headers = self.0.lock().ok()?;
        if let Some(entry) = headers.files.get(&key) {
            if entry.mode != mode || entry.image != data {
                return None;
            }
            entry.words.get()?;
            return Some(Box::new(Cursor {
                words: entry.words.clone(),
                recording: None,
                next: 0,
            }));
        }
        // Limit both the images and the token storage. A dense file can
        // exhaust its reservation; the ordinary scanner handles the tail.
        let capacity = data.len() / 3;
        let bytes = data
            .len()
            .checked_add(capacity.checked_mul(size_of::<Word>())?)?;
        if data.len() < 128 || bytes > (16 << 20) - headers.reserved {
            return None;
        }
        let mut image = Vec::new();
        let mut recording = Vec::new();
        headers.files.try_reserve(1).ok()?;
        image.try_reserve_exact(data.len()).ok()?;
        #[cfg(test)]
        let capacity = if std::mem::take(&mut headers.fail_reservation) {
            usize::MAX
        } else {
            capacity
        };
        recording.try_reserve_exact(capacity).ok()?;
        image.extend_from_slice(data);
        let words = Arc::new(OnceLock::new());
        headers.files.insert(
            key,
            Entry {
                image,
                mode,
                words: words.clone(),
            },
        );
        headers.reserved += bytes;
        Some(Box::new(Cursor {
            words,
            recording: Some(recording),
            next: 0,
        }))
    }
}

impl Drop for Cursor {
    fn drop(&mut self) {
        if let Some(words) = self.recording.take() {
            let _ = self.words.set(words);
        }
    }
}

impl PPLexer<'_, '_> {
    #[inline(always)]
    fn replay_header_token(&mut self, start: u32) -> Option<Word> {
        // Earlier conditionals may have skipped a different set of lines.
        let cursor = self.header_.as_mut()?;
        let words = cursor.words.get()?;
        while let Some(word) = words.get(cursor.next) {
            if word.start > start {
                return None;
            }
            cursor.next += 1;
            if word.start == start {
                return Some(*word);
            }
        }
        self.header_ = None;
        None
    }

    pub fn attach_header(
        &mut self,
        cache: &HeaderCache,
        id: &FileIdentity,
        opt: &PPLexerOptions<'_>,
    ) {
        self.header_ = cache.open(id, self.source_, opt);
    }

    // The spelling borrows the scanner. Return the recording offset to the
    // source stack so it can save the token once it has consumed that borrow.
    #[inline(always)]
    pub fn next_source_token(
        &mut self,
    ) -> Result<(Option<u32>, u8, LexedPPToken<'_>), SourceFailure> {
        let mut record = None;
        if let Some(cursor) = &self.header_
            && self.context_.get() == DirectiveContext::Other
            && self.macro_spelling_.is_none()
        {
            let start = self.cur_.begin;
            if cursor.recording.is_some() {
                record = Some(start);
            } else if let Some(word) = self.replay_header_token(start) {
                #[cfg(test)]
                HITS.set(HITS.get() + 1);
                self.cur_ = SourceChar {
                    code_point: self.reader_.bytes_[word.end as usize] as i32,
                    begin: word.end,
                    end: word.end + 1,
                };
                self.token_begin_ = word.begin;
                self.token_end_ = word.end;
                self.clean_end_ = word.end;
                self.dirty_ = false;
                *self.token_.spelling_flags_mut() = word.spelling;
                return Ok((None, word.space, self.finish(word.kind, word.punctuator)));
            }
        }
        Ok((record, self.skip_space()?, self.next_lexed()?))
    }

    #[inline(always)]
    pub fn record_header_token(&mut self, start: u32, space: u8) {
        let token = self.token_.record();
        let kind = token.kind;
        // Keep only tokens whose spelling and lookahead can both be read
        // directly from this image. Translated characters take the slow path.
        if !self.dirty_
            && (PPTokenKind::Identifier.0..=PPTokenKind::NonWhitespaceCharacter.0).contains(&kind.0)
            && self.clean_end_ == self.token_end_
            && self.cur_.begin == self.token_end_
            && self.cur_.end == self.token_end_ + 1
            && self.cur_.code_point == self.reader_.bytes_[self.token_end_ as usize] as i32
        {
            let words = self.header_.as_mut().unwrap().recording.as_mut().unwrap();
            words.push(Word {
                start,
                begin: self.token_begin_,
                end: self.token_end_,
                kind,
                punctuator: token.punctuator,
                spelling: token.spelling_flags,
                space,
            });
            if words.len() == words.capacity() {
                // Publish the prefix and scan the tail without recording.
                self.header_ = None;
            }
        }
    }
}

#[cfg(test)]
thread_local! {
    pub(crate) static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compat::byte_string::ByteString;

    fn source(text: &[u8]) -> SourceBuffer {
        SourceBuffer {
            bytes_: ByteString::from_bytes(text).unwrap(),
            begin_: 0,
            translation_: Default::default(),
        }
    }

    fn reader<'a>(cache: &HeaderCache, source: &'a SourceBuffer) -> PPLexer<'a, 'static> {
        let options = PPLexerOptions {
            header_names_on_request: true,
            ..Default::default()
        };
        let mut lexer = PPLexer::new(source, &options).unwrap();
        lexer.attach_header(
            cache,
            &FileIdentity {
                device: 1,
                inode: 1,
            },
            &options,
        );
        lexer
    }

    fn read(lexer: &mut PPLexer<'_, '_>, offset: u32) {
        let (record, space, token) = lexer.next_source_token().unwrap();
        assert_eq!(token.bytes(), b";");
        assert_eq!(token.begin, offset);
        if let Some(start) = record {
            lexer.record_header_token(start, space);
        }
    }

    #[test]
    fn error_publishes_only_the_valid_prefix() {
        let cache = HeaderCache::default();
        let input = source(format!(";; /*{}", "x".repeat(140)).as_bytes());
        for expected in [0, 2] {
            HITS.set(0);
            let mut lexer = reader(&cache, &input);
            read(&mut lexer, 0);
            read(&mut lexer, 1);
            assert!(lexer.next_source_token().is_err());
            assert_eq!(HITS.get(), expected);
        }
    }

    #[test]
    fn failed_reservation_allows_retry_and_dense_tail_uses_the_scanner() {
        let cache = HeaderCache::default();
        let input = source(&[b';'; 300]);
        cache.0.lock().unwrap().fail_reservation = true;
        let mut fallback = reader(&cache, &input);
        assert!(fallback.header_.is_none());
        read(&mut fallback, 0);
        assert_eq!(cache.0.lock().unwrap().reserved, 0);

        for expected in [0, 100] {
            HITS.set(0);
            let mut lexer = reader(&cache, &input);
            for offset in 0..300 {
                read(&mut lexer, offset);
                if offset == 100 {
                    assert!(lexer.header_.is_none());
                }
            }
            assert_eq!(HITS.get(), expected);
        }
    }
}
