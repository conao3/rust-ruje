use std::fmt::{self, Write};

#[derive(Debug, PartialEq)]
pub enum RujeAtom {
    Symbol(String),
    Keyword(String),
    Int(i64),
    Float(f64),
    String(String),
    Character(char),
}

impl fmt::Display for RujeAtom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RujeAtom::Symbol(value) => f.write_str(value),
            RujeAtom::Keyword(value) => write!(f, ":{value}"),
            RujeAtom::Int(value) => write!(f, "{value}"),
            RujeAtom::Float(value) => write!(f, "{value:?}"),
            RujeAtom::String(value) => {
                f.write_char('"')?;
                for c in value.chars() {
                    match c {
                        '"' => f.write_str("\\\""),
                        '\\' => f.write_str("\\\\"),
                        '\n' => f.write_str("\\n"),
                        '\r' => f.write_str("\\r"),
                        '\t' => f.write_str("\\t"),
                        '\u{0008}' => f.write_str("\\b"),
                        '\u{000c}' => f.write_str("\\f"),
                        c if c.is_control() => write!(f, "\\u{:04x}", u32::from(c)),
                        c => f.write_char(c),
                    }?;
                }
                f.write_char('"')
            }
            RujeAtom::Character(value) => match value {
                ' ' => f.write_str("\\space"),
                '\t' => f.write_str("\\tab"),
                '\n' => f.write_str("\\newline"),
                '\r' => f.write_str("\\return"),
                '\u{0008}' => f.write_str("\\backspace"),
                '\u{000c}' => f.write_str("\\formfeed"),
                c if c.is_whitespace() || c.is_control() => write!(f, "\\u{:04x}", u32::from(*c)),
                c => write!(f, "\\{c}"),
            },
        }
    }
}

impl RujeAtom {
    pub fn new_symbol<T>(value: T) -> Self
    where
        T: Into<String>,
    {
        RujeAtom::Symbol(value.into())
    }

    pub fn new_keyword<T>(value: T) -> Self
    where
        T: Into<String>,
    {
        RujeAtom::Keyword(value.into())
    }
}
