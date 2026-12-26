use std::{collections::HashSet, fmt, ops::Range};

use crate::types::{RujeAtom, RujeExp};

const MAX_DEPTH: usize = 128;
const INTEGER_INDEX_THRESHOLD: usize = 32;

/// A syntax error with a byte span and a one-based line and column.
#[derive(Debug)]
pub struct ReadError {
    message: String,
    span: Range<usize>,
    line: usize,
    column: usize,
    incomplete: bool,
}

impl ReadError {
    /// The UTF-8 byte range of the error in the original input.
    pub fn span(&self) -> Range<usize> {
        self.span.clone()
    }

    pub fn line(&self) -> usize {
        self.line
    }

    /// The column counted in Unicode scalar values, not bytes.
    pub fn column(&self) -> usize {
        self.column
    }

    /// Whether the reader reached EOF while waiting for more input.
    pub fn is_incomplete(&self) -> bool {
        self.incomplete
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for ReadError {}

type ReadResult<T> = Result<T, ReadError>;

/// Source location of the start of a reader buffer.
#[derive(Clone, Copy)]
pub struct SourcePosition {
    line: usize,
    column: usize,
    after_cr: bool,
}

impl Default for SourcePosition {
    fn default() -> Self {
        Self {
            line: 1,
            column: 1,
            after_cr: false,
        }
    }
}

impl SourcePosition {
    /// Advance past text removed from the front of the buffer.
    pub fn advance(&mut self, text: &str) {
        for c in text.chars() {
            match c {
                '\r' => {
                    self.line += 1;
                    self.column = 1;
                }
                '\n' if !self.after_cr => {
                    self.line += 1;
                    self.column = 1;
                }
                '\n' => {}
                _ => self.column += 1,
            }
            self.after_cr = c == '\r';
        }
    }
}

pub struct Reader<'a> {
    origin: SourcePosition,
    input: &'a str,
    offset: usize,
}

impl<'a> Reader<'a> {
    pub fn new(input: &'a str) -> Self {
        Self::with_origin(input, SourcePosition::default())
    }

    /// Report lines and columns relative to the source, keeping byte offsets local to input.
    pub fn with_origin(input: &'a str, origin: SourcePosition) -> Self {
        Self {
            origin,
            input,
            offset: 0,
        }
    }

    /// Read one form, retaining the original error-on-EOF behavior.
    pub fn read(&mut self) -> anyhow::Result<RujeExp> {
        Ok(self.required_form(0, self.offset, "expected a form")?)
    }

    /// Read the next form, or return None after all forms and trivia.
    pub fn read_next(&mut self) -> Result<Option<RujeExp>, ReadError> {
        self.skip_trivia(0)?;
        self.peek().map(|c| self.read_form(0, c)).transpose()
    }

    /// The UTF-8 byte offset of the next unread character.
    pub fn position(&self) -> usize {
        self.offset
    }

    fn remaining(&self) -> &'a str {
        &self.input[self.offset..]
    }

    fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.offset += c.len_utf8();
        Some(c)
    }

    fn take_while(&mut self, predicate: impl Fn(char) -> bool) -> &'a str {
        let start = self.offset;
        while self.peek().is_some_and(&predicate) {
            self.bump();
        }
        &self.input[start..self.offset]
    }

    fn error(&self, span: Range<usize>, message: impl Into<String>, incomplete: bool) -> ReadError {
        let mut location = self.origin;
        location.advance(&self.input[..span.start]);
        ReadError {
            message: message.into(),
            span,
            line: location.line,
            column: location.column,
            incomplete,
        }
    }

    fn depth_guard(&self, depth: usize) -> ReadResult<()> {
        if depth >= MAX_DEPTH {
            let end = self.offset + self.peek().map_or(0, char::len_utf8);
            return Err(self.error(self.offset..end, "reader nesting limit exceeded", false));
        }
        Ok(())
    }

    fn skip_trivia(&mut self, depth: usize) -> ReadResult<()> {
        loop {
            self.take_while(is_whitespace);
            match self.peek() {
                Some(';') => {
                    self.take_while(|c| !matches!(c, '\r' | '\n'));
                }
                Some('#') if self.remaining().starts_with("#_") => {
                    self.depth_guard(depth)?;
                    let start = self.offset;
                    self.offset += 2;
                    self.required_form(depth + 1, start, "expected a form after '#_'")?;
                }
                _ => return Ok(()),
            }
        }
    }

    fn required_form(&mut self, depth: usize, start: usize, message: &str) -> ReadResult<RujeExp> {
        self.skip_trivia(depth)?;
        self.form_after_trivia(depth, start, message)
    }

    fn form_after_trivia(
        &mut self,
        depth: usize,
        start: usize,
        message: &str,
    ) -> ReadResult<RujeExp> {
        let Some(first) = self.peek() else {
            return Err(self.error(start..self.offset, message, true));
        };
        self.read_form(depth, first)
    }

    fn read_form(&mut self, depth: usize, first: char) -> ReadResult<RujeExp> {
        self.depth_guard(depth)?;
        let start = self.offset;
        match first {
            '(' => self.read_collection(start, depth, Collection::List),
            '[' => self.read_collection(start, depth, Collection::Vector),
            '{' => self.read_collection(start, depth, Collection::Map),
            '"' => self.read_string(start),
            '\\' => self.read_character(start),
            '^' => self.read_metadata(start, depth),
            '#' => {
                self.bump();
                match self.peek() {
                    Some('{') => self.read_collection(start, depth, Collection::Set),
                    Some(c) => Err(self.error(
                        start..self.offset + c.len_utf8(),
                        format!("unsupported reader dispatch '#{c}'"),
                        false,
                    )),
                    None => {
                        Err(self.error(start..self.offset, "expected a dispatch after '#'", true))
                    }
                }
            }
            ')' | ']' | '}' => {
                Err(self.error(start..start + 1, format!("unexpected '{first}'"), false))
            }
            _ => self.read_atom(start),
        }
    }

    fn read_collection(
        &mut self,
        start: usize,
        depth: usize,
        collection: Collection,
    ) -> ReadResult<RujeExp> {
        self.bump();
        let closing = collection.closing();
        let mut items = Vec::new();
        let mut entries = Vec::new();
        let mut pending_key = None;
        let mut integers = HashSet::new();

        loop {
            self.skip_trivia(depth + 1)?;
            let item_start = self.offset;
            let first = match self.peek() {
                Some(c) if c == closing => {
                    self.bump();
                    if pending_key.is_some() {
                        return Err(self.error(
                            item_start..self.offset,
                            "map key has no value",
                            false,
                        ));
                    }
                    break;
                }
                Some(c @ (')' | ']' | '}')) => {
                    return Err(self.error(
                        item_start..item_start + 1,
                        format!("expected '{closing}', found '{c}'"),
                        false,
                    ));
                }
                None => {
                    return Err(self.error(
                        start..self.offset,
                        format!("expected '{closing}' before end of input"),
                        true,
                    ));
                }
                Some(c) => c,
            };
            let item = self.read_form(depth + 1, first)?;
            match collection {
                Collection::Map => {
                    if let Some(key) = pending_key.take() {
                        entries.push((key, item));
                    } else {
                        if is_duplicate(&item, &mut integers, entries.iter().map(|(key, _)| key)) {
                            return Err(self.error(
                                item_start..self.offset,
                                "duplicate map key",
                                false,
                            ));
                        }
                        pending_key = Some(item);
                    }
                }
                Collection::Set if is_duplicate(&item, &mut integers, items.iter()) => {
                    return Err(self.error(item_start..self.offset, "duplicate set member", false));
                }
                _ => items.push(item),
            }
        }

        Ok(match collection {
            Collection::List => RujeExp::List(items),
            Collection::Vector => RujeExp::Vector(items),
            Collection::Map => RujeExp::Map(entries),
            Collection::Set => RujeExp::Set(items),
        })
    }

    fn read_string(&mut self, start: usize) -> ReadResult<RujeExp> {
        self.bump();
        let mut result = String::new();
        while let Some(c) = self.bump() {
            match c {
                '"' => return Ok(RujeAtom::String(result).into()),
                '\\' => {
                    let escape_start = self.offset - 1;
                    let escaped = match self.bump() {
                        Some('n') => '\n',
                        Some('r') => '\r',
                        Some('t') => '\t',
                        Some('b') => '\u{0008}',
                        Some('f') => '\u{000c}',
                        Some('"') => '"',
                        Some('\\') => '\\',
                        Some('u') => self.read_unicode_escape(escape_start)?,
                        Some(c) => {
                            let message =
                                format!("invalid string escape: backslash followed by {c:?}");
                            return Err(self.error(escape_start..self.offset, message, false));
                        }
                        None => {
                            return Err(self.error(
                                escape_start..self.offset,
                                "unfinished string escape",
                                true,
                            ));
                        }
                    };
                    result.push(escaped);
                }
                _ => result.push(c),
            }
        }
        Err(self.error(start..self.offset, "unterminated string literal", true))
    }

    fn read_unicode_escape(&mut self, start: usize) -> ReadResult<char> {
        let digits_start = self.offset;
        for _ in 0..4 {
            match self.bump() {
                Some(c) if c.is_ascii_hexdigit() => {}
                Some(_) => {
                    return Err(self.error(
                        start..self.offset,
                        "expected four hexadecimal digits after '\\u'",
                        false,
                    ));
                }
                None => {
                    return Err(self.error(start..self.offset, "unfinished Unicode escape", true))
                }
            }
        }
        let digits = &self.input[digits_start..self.offset];
        decode_unicode(digits).ok_or_else(|| {
            self.error(
                start..self.offset,
                "escape does not represent a Unicode scalar",
                false,
            )
        })
    }

    fn read_character(&mut self, start: usize) -> ReadResult<RujeExp> {
        self.bump();
        let token_start = self.offset;
        let Some(first) = self.bump() else {
            return Err(self.error(start..self.offset, "expected a character after '\\'", true));
        };
        if !is_boundary(first) {
            self.take_while(|c| !is_boundary(c));
        }
        let token = &self.input[token_start..self.offset];
        let value = match token {
            "newline" => Some('\n'),
            "return" => Some('\r'),
            "space" => Some(' '),
            "tab" => Some('\t'),
            "backspace" => Some('\u{0008}'),
            "formfeed" => Some('\u{000c}'),
            _ if token.len() == first.len_utf8() && !first.is_whitespace() => Some(first),
            _ if token.starts_with('u') => token.strip_prefix('u').and_then(decode_unicode),
            _ => None,
        }
        .ok_or_else(|| self.error(start..self.offset, "invalid character literal", false))?;
        Ok(RujeAtom::Character(value).into())
    }

    fn read_metadata(&mut self, start: usize, depth: usize) -> ReadResult<RujeExp> {
        self.bump();
        self.skip_trivia(depth + 1)?;
        let spec_start = self.offset;
        let spec = self.form_after_trivia(depth + 1, start, "expected metadata after '^'")?;
        let metadata = match spec {
            RujeExp::Map(_) => spec,
            RujeExp::Atom(RujeAtom::Keyword(_)) => {
                RujeExp::Map(vec![(spec, RujeAtom::new_symbol("true").into())])
            }
            RujeExp::Atom(RujeAtom::Symbol(_) | RujeAtom::String(_)) if is_metadata_tag(&spec) => {
                RujeExp::Map(vec![(RujeAtom::new_keyword("tag").into(), spec)])
            }
            _ => {
                return Err(self.error(
                    spec_start..self.offset,
                    "metadata must be a map, keyword, symbol, or string",
                    false,
                ));
            }
        };
        // Expanded shorthand nests its entry one level deeper, like an explicit map.
        if depth + 2 >= MAX_DEPTH && metadata != RujeExp::Map(vec![]) {
            return Err(self.error(
                spec_start..self.offset,
                "reader nesting limit exceeded",
                false,
            ));
        }

        self.skip_trivia(depth + 1)?;
        let target_start = self.offset;
        let target = self.form_after_trivia(depth + 1, start, "expected a form after metadata")?;
        if matches!(target, RujeExp::Atom(_)) && !is_symbol(&target) {
            return Err(self.error(
                target_start..self.offset,
                "metadata requires a symbol or collection",
                false,
            ));
        }
        // Keep metadata in the existing AST without pretending to evaluate it.
        Ok(RujeExp::List(vec![
            RujeAtom::new_symbol("with-meta").into(),
            target,
            metadata,
        ]))
    }

    fn read_atom(&mut self, start: usize) -> ReadResult<RujeExp> {
        let token = self.take_while(|c| !is_boundary(c));
        let value = if let Some(keyword) = token.strip_prefix(':') {
            if keyword.starts_with(':') {
                return Err(self.error(
                    start..self.offset,
                    "auto-resolved keywords are not supported",
                    false,
                ));
            }
            if keyword.is_empty()
                || keyword.ends_with(':')
                || keyword.contains("::")
                || (keyword != "/"
                    && (keyword.split('/').any(str::is_empty) || keyword.matches('/').count() > 1))
            {
                return Err(self.error(start..self.offset, "invalid keyword", false));
            }
            RujeAtom::new_keyword(keyword)
        } else if looks_numeric(token) {
            if token.contains(['.', 'e', 'E']) {
                let number = token
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
                    .ok_or_else(|| {
                        self.error(
                            start..self.offset,
                            "invalid or out-of-range decimal float",
                            false,
                        )
                    })?;
                RujeAtom::Float(number)
            } else {
                let number = token.parse::<i64>().map_err(|_| {
                    self.error(
                        start..self.offset,
                        "invalid or out-of-range decimal integer",
                        false,
                    )
                })?;
                RujeAtom::Int(number)
            }
        } else {
            RujeAtom::new_symbol(token)
        };
        Ok(value.into())
    }
}

enum Collection {
    List,
    Vector,
    Map,
    Set,
}

impl Collection {
    fn closing(&self) -> char {
        match self {
            Self::List => ')',
            Self::Vector => ']',
            Self::Map | Self::Set => '}',
        }
    }
}

/// Scan small collections. In larger ones, index integers, which only equal integers.
fn is_duplicate<'a>(
    item: &RujeExp,
    integers: &mut HashSet<i64>,
    mut seen: impl ExactSizeIterator<Item = &'a RujeExp>,
) -> bool {
    match item {
        RujeExp::Atom(RujeAtom::Int(value)) if seen.len() >= INTEGER_INDEX_THRESHOLD => {
            if integers.is_empty() {
                integers.extend(seen.filter_map(|other| match other {
                    RujeExp::Atom(RujeAtom::Int(value)) => Some(*value),
                    _ => None,
                }));
            }
            !integers.insert(*value)
        }
        _ => seen.any(|other| other == item),
    }
}

fn is_whitespace(c: char) -> bool {
    c.is_whitespace() || c == ','
}

fn is_boundary(c: char) -> bool {
    is_whitespace(c)
        || matches!(
            c,
            '(' | ')' | '[' | ']' | '{' | '}' | ';' | '"' | '\\' | '^'
        )
}

fn looks_numeric(token: &str) -> bool {
    let unsigned = token.strip_prefix(['+', '-']).unwrap_or(token);
    unsigned
        .strip_prefix('.')
        .unwrap_or(unsigned)
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_digit)
}

fn decode_unicode(digits: &str) -> Option<char> {
    if digits.len() != 4 || !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    char::from_u32(u32::from_str_radix(digits, 16).ok()?)
}

fn is_symbol(exp: &RujeExp) -> bool {
    matches!(exp, RujeExp::Atom(RujeAtom::Symbol(s)) if !matches!(s.as_str(), "true" | "false" | "nil"))
}

fn is_metadata_tag(exp: &RujeExp) -> bool {
    is_symbol(exp) || matches!(exp, RujeExp::Atom(RujeAtom::String(_)))
}
