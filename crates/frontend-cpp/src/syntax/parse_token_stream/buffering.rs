use super::arena_h::MonotonicArena;
use super::c_float_pragmas_h::{CFloatPragma, CFloatPragmas, CPragmaSetting};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::parse_token_stream_h::{
    Convention, FloatPragmaChange, PackChange, ParseError, ParseTokenFailure, ParseTokenKind,
    ParseTokenStream, ParseTokenThrown, PragmaLog, ReadAs, Replay, StoredHead, StoredToken,
    StoredValue, TokenRun, VisibilityChange, kFirstShiftHalf, kQuietSystemToken, kSecondShiftHalf,
    kStoredBitIntLiteral, kStringLiteral, kUnsignedBitIntLiteral, kVectorcallMark,
    kWideImaginaryLiteral,
};
use super::parser_state_h::ParseDemand;
use super::post_token_h::{LiteralForm, PostTokenKind};
use super::post_tokenizer_h::ParserPostTokenizer;
use super::string_literal_value_h::StringLiteralValue;
use super::telemetry_h::{self as telemetry, Counter, SmallCounter};
use super::token_kind_h::TokenKind;
use super::visibility_pragma_h::VisibilityPragma;
use crate::compat::stage::{Run, Runs};
use crate::compat::storage_slot::StorageSlot;
use crate::compat::{BadAlloc, vector};
use std::cell::{Cell, RefCell};

const kCompactThreshold: u32 = 4096;

impl<'a, E: ParseTokenThrown> ParseTokenStream<'a, E> {
    pub(super) fn empty(
        input: &'a mut ParserPostTokenizer<'a, E>,
        spellings: MonotonicArena<'a>,
        c_source: bool,
        pragmas: &'a PragmaLog,
    ) -> Self {
        Self {
            input_: RefCell::new(input),
            spellings_: spellings,
            c_source_: c_source,
            window_: StorageSlot::new(Vec::new()),
            replays_: StorageSlot::new(Vec::new()),
            position_: Cell::new(0),
            retained_: Cell::new(0),
            base_: Cell::new(0),
            finished_: Cell::new(false),
            end_: StoredToken {
                value: StoredValue::Plain(StoredHead {
                    kind: ParseTokenKind::EndOfFile,
                    simple: TokenKind(0),
                    flags: 0,
                    location: 0,
                }),
                spelling: c"".to_bytes(),
            },
            tokens_read_: Cell::new(Counter::default()),
            peak_window_: Cell::new(SmallCounter::default()),
            pack_state_: None,
            last_pack_: Cell::new(0),
            pack_changes_: StorageSlot::new(Vec::new()),
            pragmas_: pragmas,
            replaced_: Vec::new(),
            declspec_: Cell::new(u32::MAX),
            conventions_: RefCell::new(Vec::new()),
            rewrites_: Cell::new(false),
            prelude_begin_: 0,
            prelude_end_: 0,
            prelude_done_: Cell::new(false),
            prelude_tokens_: Cell::new(0),
        }
    }
    /// Take back the end of file, so that the producer is asked again.
    pub fn take_back_end(&mut self) {
        let mut at = 0;
        while at < self.window_.len()
            && self.window_.at(at).head().kind != ParseTokenKind::EndOfFile
        {
            at += 1;
        }
        self.window_.truncate(at);
        self.finished_.set(false);
    }
    #[inline(never)]
    pub fn advance(&self) {
        if !self.replays_.is_empty() {
            if self.position_.get() < self.replays_.last().unwrap().run.len() {
                self.position_.set(self.position_.get().wrapping_add(1));
            }
            return;
        }
        if (self.position_.get() as usize) < self.window_.len()
            && self.window_.at(self.position_.get() as usize).head().kind
                != ParseTokenKind::EndOfFile
        {
            self.position_.set(self.position_.get().wrapping_add(1));
        }
        if self.retained_.get() == 0 && self.position_.get() >= kCompactThreshold {
            self.window_.drain_prefix(self.position_.get() as usize);
            self.base_.set(
                self.base_
                    .get()
                    .wrapping_add(u64::from(self.position_.get())),
            );
            self.position_.set(0);
        }
    }
    pub(super) fn capture<'s, R: 's, M: Copy>(
        &self,
        begin: u32,
        end: u32,
        runs: &Runs<'_, 's, R, M, StoredToken<'a>>,
    ) -> Result<Run<'s, StoredToken<'a>>, BadAlloc> {
        if !self.replays_.is_empty() {
            return Ok(runs.subrun(begin, end).expect("retained replay range"));
        }
        // Give the arena copier a contiguous slice without lending a
        // reference into a mutable slot. Only the Vec header moves. The
        // copy calls no grammar code, and the guard restores the window
        // on allocation failure and unwind as well as success.
        struct Window<'p, T: Copy>(&'p StorageSlot<Vec<T>>, Vec<T>);
        impl<T: Copy> Drop for Window<'_, T> {
            fn drop(&mut self) {
                self.0.swap(&mut self.1);
            }
        }
        let mut window = Window(&self.window_, Vec::new());
        self.window_.swap(&mut window.1);
        runs.copy(
            &window.1[begin as usize..end as usize],
            self.base_.get().wrapping_add(u64::from(begin)),
        )
    }
    pub(super) fn push_run(&self, run: TokenRun) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.replays_.push(Replay {
            run,
            saved_position: self.position_.get(),
        }));
        self.position_.set(0);
        Ok(())
    }
    pub fn pop_run(&self) {
        self.position_
            .set(self.replays_.last().unwrap().saved_position);
        self.replays_.pop();
    }
    pub fn pack_at(&self, ordinal: u64) -> u32 {
        let mut pack = 0;
        let mut low = 0usize;
        let mut high = self.pack_changes_.len();
        while low < high {
            let middle = low.wrapping_add(high) / 2;
            if self.pack_changes_.at(middle).ordinal <= ordinal {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        if low != 0 {
            pack = self.pack_changes_.at(low - 1).pack;
        }
        pack
    }
}

impl PragmaLog {
    pub(super) fn publish_visibility(&self, visibility: VisibilityPragma) -> Result<(), BadAlloc> {
        let ordinal = self.ordinal.get();
        let mut changes = self.visibility_changes.borrow_mut();
        if let Some(change) = changes.last_mut()
            && change.ordinal == ordinal
        {
            change.visibility = visibility;
        } else {
            crate::compat::cpp_try!(vector::push(
                &mut changes,
                VisibilityChange {
                    ordinal,
                    visibility
                },
            ));
        }
        Ok(())
    }

    pub(super) fn publish_c_float(
        &self,
        pragma: CFloatPragma,
        setting: CPragmaSetting,
    ) -> Result<(), BadAlloc> {
        let ordinal = self.ordinal.get();
        let changes = &mut *self.float_changes.borrow_mut();
        if changes
            .last()
            .is_none_or(|change| change.ordinal != ordinal)
        {
            crate::compat::cpp_try!(vector::push(
                changes,
                FloatPragmaChange {
                    ordinal,
                    settings: CFloatPragmas::default()
                },
            ));
        }
        let settings = &mut changes.last_mut().unwrap().settings;
        match pragma {
            CFloatPragma::FenvAccess => settings.fenv = setting,
            CFloatPragma::FpContract => settings.contract = setting,
            CFloatPragma::CxLimitedRange => settings.complex_range = setting,
            CFloatPragma::None => {}
        }
        Ok(())
    }
}

impl<'a, E: ParseTokenThrown> ParseTokenStream<'a, E> {
    pub(super) fn observed_visibility_at(&self, ordinal: u64) -> VisibilityPragma {
        let changes = self.pragmas_.visibility_changes.borrow();
        let mut first = 0;
        let mut count = changes.len();
        while count != 0 {
            let step = count / 2;
            let middle = first + step;
            if ordinal < changes[middle].ordinal {
                count = step;
            } else {
                first = middle + 1;
                count -= step + 1;
            }
        }
        if first == 0 {
            VisibilityPragma::default()
        } else {
            changes[first - 1].visibility
        }
    }

    pub(super) fn apply_published_c_float(&self, state: &mut CFloatPragmas) {
        let changes = self.pragmas_.float_changes.borrow();
        if changes.is_empty() {
            return;
        }
        let ordinal = self.absolute_position();
        let mut first = 0;
        let mut count = changes.len();
        while count != 0 {
            let step = count / 2;
            let middle = first + step;
            if changes[middle].ordinal < ordinal {
                first = middle + 1;
                count -= step + 1;
            } else {
                count = step;
            }
        }
        let Some(event) = changes.get(first) else {
            return;
        };
        if event.ordinal != ordinal {
            return;
        }
        if event.settings.fenv != CPragmaSetting::Unspecified {
            state.fenv = event.settings.fenv;
        }
        if event.settings.contract != CPragmaSetting::Unspecified {
            state.contract = event.settings.contract;
        }
        if event.settings.complex_range != CPragmaSetting::Unspecified {
            state.complex_range = event.settings.complex_range;
        }
    }
    fn publish_plain(
        &self,
        mut token: StoredHead,
        tokens: &[(TokenKind, &'static [u8])],
    ) -> Result<(), ParseTokenFailure<E>> {
        token.kind = ParseTokenKind::Simple;
        for &(simple, spelling) in tokens {
            token.simple = simple;
            self.window_.push(StoredToken {
                value: StoredValue::Plain(token),
                spelling,
            })?;
        }
        Ok(())
    }

    #[cold]
    fn publish_read_as(
        &self,
        mut token: StoredHead,
        tokens: ReadAs<'a>,
    ) -> Result<(), ParseTokenFailure<E>> {
        match tokens {
            ReadAs::Nothing => {}
            ReadAs::Literal(spelling) => {
                token.kind = ParseTokenKind::Literal;
                self.window_.push(StoredToken {
                    value: StoredValue::Plain(token),
                    spelling,
                })?;
            }
            ReadAs::LongLong => {
                token.simple = TokenKind::KW_LONG;
                for _ in 0..2 {
                    self.window_.push(StoredToken {
                        value: StoredValue::Plain(token),
                        spelling: b"long",
                    })?;
                }
            }
            ReadAs::Name(identifier) => {
                token.kind = ParseTokenKind::Identifier;
                self.window_.push(StoredToken {
                    value: StoredValue::Name(token, Some(identifier)),
                    spelling: identifier.spelling_bytes(),
                })?;
            }
            ReadAs::Declspec(identifier) => {
                self.declspec_.set(self.window_.len() as u32);
                self.rewrites_.set(true);
                return self.publish_read_as(token, ReadAs::Name(identifier));
            }
            ReadAs::Assume => {
                // `__assume(e)` is `(void)sizeof !(e)`.
                self.publish_plain(
                    token,
                    &[
                        (TokenKind::OP_LPAREN, b"("),
                        (TokenKind::KW_VOID, b"void"),
                        (TokenKind::OP_RPAREN, b")"),
                        (TokenKind::KW_SIZEOF, b"sizeof"),
                        (TokenKind::OP_LNOT, b"!"),
                    ],
                )?;
            }
            ReadAs::Vectorcall => {
                vector::push(
                    &mut self.conventions_.borrow_mut(),
                    (token, Convention::Declarator),
                )?;
                self.rewrites_.set(true);
            }
            ReadAs::Unsupported(message) => {
                return Err(ParseTokenFailure::Parse(ParseError::new(
                    token.location,
                    message,
                )?));
            }
        }
        Ok(())
    }

    // Only `fill` calls it, so that the producer is inlined there too.
    #[inline(always)]
    fn publish_post(&self) -> Result<(), ParseTokenFailure<E>> {
        let stream = self;
        // The synchronous observers share only this ordinal and their logs.
        // Keep the tokenizer's output borrowed until the token is published.
        stream
            .pragmas_
            .ordinal
            .set(stream.base_.get().wrapping_add(stream.window_.len() as u64));
        let mut producer = stream.input_.borrow_mut();
        let (input, kept) =
            crate::compat::cpp_try!(producer.next_parser().map_err(ParseTokenFailure::Input));
        let post = &input.token_;
        if let Some(pack) = stream
            .pack_state_
            .map(Cell::get)
            .filter(|&pack| pack != stream.last_pack_.get())
        {
            std::hint::cold_path();
            stream.last_pack_.set(pack);
            crate::compat::cpp_try!(stream.pack_changes_.push(PackChange {
                ordinal: stream.base_.get().wrapping_add(stream.window_.len() as u64),
                pack: stream.last_pack_.get(),
            }));
        }
        if {
            let pending = !stream.prelude_done_.get();
            if pending {
                std::hint::cold_path();
            }
            pending
        } && !(post.begin >= stream.prelude_begin_ && post.begin < stream.prelude_end_)
        {
            stream.prelude_done_.set(true);
            stream
                .prelude_tokens_
                .set(stream.base_.get().wrapping_add(stream.window_.len() as u64));
        }
        let mut spelling = kept.bytes.unwrap_or_default();
        let mut value = None;
        let mut token = StoredHead {
            // Every defined switch arm assigns kind before it is used.
            kind: ParseTokenKind::Simple,
            flags: if post.quiet_system_macro {
                kQuietSystemToken
            } else {
                0
            },
            location: post.begin,
            simple: TokenKind::KW_ALIGNAS,
        };
        #[cfg(not(feature = "telemetry-off"))]
        {
            stream
                .tokens_read_
                .set(stream.tokens_read_.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut count = stream.tokens_read_.get();
            count.pre_increment();
            stream.tokens_read_.set(count);
        }
        match post.kind {
            PostTokenKind::Simple => {
                token.kind = ParseTokenKind::Simple;
                token.simple = post.simple;
                if post.simple == TokenKind::OP_RSHIFT {
                    std::hint::cold_path();
                    token.simple = TokenKind::OP_GT;
                    token.flags = kFirstShiftHalf;
                    crate::compat::cpp_try!(stream.window_.push(StoredToken {
                        value: StoredValue::Plain(token),
                        spelling: &spelling[..1],
                    }));
                    token.flags = kSecondShiftHalf;
                    token.location = post.begin.wrapping_add(1);
                    spelling = &spelling[1..2];
                }
            }
            PostTokenKind::Identifier => {
                let handling = kept.identifier.map_or(0, Identifier::handling);
                if handling != 0
                    && let Some(&tokens) = stream.replaced_.get(usize::from(handling) - 1)
                {
                    return stream.publish_read_as(token, tokens);
                }
                token.kind = ParseTokenKind::Identifier;
                value = Some(StoredValue::Name(token, kept.identifier));
            }
            PostTokenKind::Literal | PostTokenKind::UserDefinedLiteral => {
                token.kind = if post.kind == PostTokenKind::Literal {
                    ParseTokenKind::Literal
                } else {
                    ParseTokenKind::UserDefinedLiteral
                };
                if post.form == LiteralForm::String {
                    token.flags = kStringLiteral;
                    let empty = &super::post_tokenizer_cpp::EMPTY_STRING_SPELLING;
                    let source: &[u8] = if post.source.text == empty.as_ptr() {
                        empty
                    } else {
                        input.strings_.source_bytes()
                    };
                    spelling = crate::compat::cpp_try!(stream.spellings_.copy_bytes_slice(source));
                    // Only the lexer knows a 16-bit wchar_t, which it states
                    // as the type that C gives it.
                    let short_wide =
                        !stream.c_source_ && post.r#type == FundamentalType::UnsignedShortInt;
                    if stream.c_source_ || short_wide && post.kind == PostTokenKind::Literal {
                        let record = crate::compat::cpp_try!(stream.spellings_.copy_counted_bytes(
                            input.strings_.bytes(),
                            || {
                                let width = if post.size == post.elements {
                                    1
                                } else if post.size == 2 * post.elements {
                                    2
                                } else {
                                    4
                                };
                                StringLiteralValue {
                                    count: post.elements,
                                    element: if short_wide {
                                        FundamentalType::WcharT
                                    } else {
                                        post.r#type
                                    },
                                    width,
                                    numeric_escapes: post.numeric_string_escapes,
                                }
                                .into_header()
                            }
                        ));
                        value = Some(StoredValue::String(token, record));
                    }
                } else if post.form == LiteralForm::Imaginary {
                    token.kind = ParseTokenKind::ImaginaryLiteral;
                    token.flags |= post.r#type.0;
                    let number = post.value.imaginary_value();
                    if number > usize::MAX as u64 {
                        let word = crate::compat::cpp_try!(stream.spellings_.alloc_node(number));
                        token.flags |= kWideImaginaryLiteral;
                        value = Some(StoredValue::Word(token, word.as_ref()));
                    } else {
                        value = Some(StoredValue::Immediate(token, number as usize));
                    }
                } else if post.form == LiteralForm::Floating && post.kind == PostTokenKind::Literal
                {
                    let slot =
                        crate::compat::cpp_try!(stream.spellings_.allocate_uninit::<[u64; 2]>());
                    let mut bits = [0u8; 16];
                    let size = post.size as usize;
                    bits[..size].copy_from_slice(&input.scalar_[..size]);
                    let words = slot.write_node(scalar_words(&bits));
                    token.kind = ParseTokenKind::FloatingLiteral;
                    token.flags = post.r#type.0;
                    value = Some(StoredValue::Pair(token, words.as_ref()));
                } else if post.form == LiteralForm::BitInt {
                    token.kind = ParseTokenKind::BitIntLiteral;
                    token.simple = TokenKind(post.elements as u8);
                    if post.r#type == FundamentalType::UnsignedInt {
                        token.flags |= kUnsignedBitIntLiteral;
                    }
                    let low = u64::from_ne_bytes(input.scalar_[..8].try_into().unwrap());
                    if token.simple.0 > 64 || low > usize::MAX as u64 {
                        token.flags |= kStoredBitIntLiteral;
                        value = Some(if post.size == 8 {
                            let word = crate::compat::cpp_try!(stream.spellings_.alloc_node(low));
                            StoredValue::Word(token, word.as_ref())
                        } else {
                            let slot = crate::compat::cpp_try!(
                                stream.spellings_.allocate_uninit::<[u64; 2]>()
                            );
                            let words = slot.write_node(scalar_words(&input.scalar_));
                            StoredValue::Pair(token, words.as_ref())
                        });
                    } else {
                        value = Some(StoredValue::Immediate(token, low as usize));
                    }
                }
            }
            PostTokenKind::EndOfFile => {
                token = stream.end_.head();
                spelling = stream.end_.spelling;
                token.location = post.begin;
                stream.finished_.set(true);
            }
            PostTokenKind::Invalid => {
                return Err(ParseTokenFailure::Parse(crate::compat::cpp_try!(
                    ParseError::new(post.begin, c"invalid token")
                )));
            }
            _ => unreachable!("post-token kind outside the frozen source domain"),
        }
        crate::compat::cpp_try!(stream.window_.push(StoredToken {
            value: value.unwrap_or(StoredValue::Plain(token)),
            spelling,
        }));
        Ok(())
    }
}

#[inline(always)]
fn scalar_words(bytes: &[u8; 16]) -> [u64; 2] {
    [
        u64::from_ne_bytes(bytes[..8].try_into().unwrap()),
        u64::from_ne_bytes(bytes[8..].try_into().unwrap()),
    ]
}

impl<'a, E: ParseTokenThrown> ParseDemand<'_, 'a, E> {
    /// Buffered hits project a checked record copy. The producer is
    /// borrowed only while publishing a new post-token.
    #[inline(always)]
    pub(super) fn observe<T>(
        &mut self,
        ahead: u32,
        project: impl FnOnce(&StoredToken<'a>) -> T,
    ) -> Result<T, ParseTokenFailure<E>> {
        let tokens = self.stream();
        if !tokens.replays_.is_empty() {
            let index = tokens.position_.get().wrapping_add(ahead);
            return Ok(if let Some(record) = self.replay.token(index) {
                project(&record)
            } else {
                std::hint::cold_path();
                project(&tokens.end_)
            });
        }
        let index = tokens.position_.get().wrapping_add(ahead);
        if (index as usize) < tokens.window_.len() {
            return Ok(project(&tokens.window_.at(index as usize)));
        }
        crate::compat::cpp_try!(tokens.fill(index.wrapping_add(1)));
        Ok(project(&tokens.window_.at(index as usize)))
    }
}

impl<E: ParseTokenThrown> ParseTokenStream<'_, E> {
    /// See to the tokens from `first` on that have come into the window.
    /// Returns how many tokens the window must hold to go on.
    #[cold]
    fn rewrite(&self, mut first: usize) -> Result<usize, ParseTokenFailure<E>> {
        if self.declspec_.get() != u32::MAX {
            let declspec = self.declspec_.get() as usize;
            if self.window_.len() < declspec + 4 && !self.finished_.get() {
                return Ok(declspec + 4);
            }
            crate::compat::cpp_try!(self.read_declspec());
            first = declspec;
        }
        let mut conventions = self.conventions_.borrow_mut();
        let end = self.window_.len();
        for index in first..end {
            let token = self.window_.at(index).head();
            let kind = if token.kind == ParseTokenKind::Simple {
                Some(token.simple)
            } else {
                None
            };
            let ended = token.kind == ParseTokenKind::EndOfFile
                || matches!(kind, Some(TokenKind::OP_SEMICOLON | TokenKind::OP_LBRACE));
            let mut at = 0;
            while at < conventions.len() {
                let (mark, state) = conventions[at];
                let next = match (state, kind) {
                    (Convention::Parameters(1), Some(TokenKind::OP_RPAREN)) => {
                        let mut mark = mark;
                        mark.kind = ParseTokenKind::Identifier;
                        mark.flags |= kVectorcallMark;
                        self.window_.push(StoredToken {
                            value: StoredValue::Name(mark, None),
                            spelling: b"__vectorcall",
                        })?;
                        None
                    }
                    (Convention::Parameters(depth), Some(TokenKind::OP_RPAREN)) => {
                        Some(Convention::Parameters(depth - 1))
                    }
                    (Convention::Parameters(depth), Some(TokenKind::OP_LPAREN)) => {
                        Some(Convention::Parameters(depth + 1))
                    }
                    (Convention::Parameters(_), _) if token.kind != ParseTokenKind::EndOfFile => {
                        Some(state)
                    }
                    _ if ended => None,
                    (Convention::Declarator | Convention::Outer, Some(TokenKind::OP_LPAREN)) => {
                        Some(Convention::Parameters(1))
                    }
                    (Convention::Declarator, Some(TokenKind::OP_RPAREN)) => Some(Convention::Outer),
                    (Convention::Declarator, Some(TokenKind::KW_OPERATOR)) => {
                        Some(Convention::Operator)
                    }
                    // The parentheses of `operator()` are part of its name.
                    (Convention::Operator, Some(TokenKind::OP_LPAREN)) => Some(state),
                    (Convention::Operator, _) => Some(Convention::Declarator),
                    (Convention::Outer, _) => None,
                    _ => Some(state),
                };
                if let Some(next) = next {
                    conventions[at].1 = next;
                    at += 1;
                } else {
                    conventions.remove(at);
                }
            }
        }
        if conventions.is_empty() {
            self.rewrites_.set(false);
        }
        Ok(0)
    }

    /// Replace `__declspec(thread)` with `__thread` before the parser sees it.
    #[cold]
    fn read_declspec(&self) -> Result<(), ParseTokenFailure<E>> {
        let first = self.declspec_.replace(u32::MAX) as usize;
        if self.window_.len() < first + 4 {
            return Ok(());
        }
        let simple = |index: usize, kind| {
            let token = self.window_.at(first + index).head();
            token.kind == ParseTokenKind::Simple && token.simple == kind
        };
        if simple(1, TokenKind::OP_LPAREN)
            && self.window_.at(first + 2).spelling == b"thread"
            && simple(3, TokenKind::OP_RPAREN)
        {
            let mut token = self.window_.at(first).head();
            token.kind = ParseTokenKind::Simple;
            token.simple = TokenKind::KW_THREAD_LOCAL;
            self.window_.truncate(first);
            self.window_.push(StoredToken {
                value: StoredValue::Plain(token),
                spelling: b"__thread",
            })?;
        }
        Ok(())
    }

    #[inline(never)]
    fn fill(&self, count: u32) -> Result<(), ParseTokenFailure<E>> {
        let mut count = count as usize;
        while self.window_.len() < count {
            if self.finished_.get() {
                crate::compat::cpp_try!(self.window_.push(self.end_));
                continue;
            }
            let first = self.window_.len();
            crate::compat::cpp_try!(self.publish_post());
            if self.rewrites_.get() {
                count = count.max(crate::compat::cpp_try!(self.rewrite(first)));
            }
        }
        let mut peak = self.peak_window_.get();
        telemetry::note_peak(&mut peak, self.window_.len());
        self.peak_window_.set(peak);
        Ok(())
    }
}
