use std::fmt;

use crate::types::RujeAtom;

#[derive(Debug, PartialEq)]
pub enum RujeExp {
    Atom(RujeAtom),
    List(Vec<RujeExp>),
    Vector(Vec<RujeExp>),
    Map(Vec<(RujeExp, RujeExp)>),
    Set(Vec<RujeExp>),
}

impl fmt::Display for RujeExp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Atom(atom) => write!(f, "{atom}"),
            Self::List(items) => write_items(f, "(", items, ")"),
            Self::Vector(items) => write_items(f, "[", items, "]"),
            Self::Set(items) => write_items(f, "#{", items, "}"),
            Self::Map(entries) => {
                f.write_str("{")?;
                for (index, (key, value)) in entries.iter().enumerate() {
                    if index > 0 {
                        f.write_str(" ")?;
                    }
                    write!(f, "{key} {value}")?;
                }
                f.write_str("}")
            }
        }
    }
}

fn write_items(
    f: &mut fmt::Formatter<'_>,
    open: &str,
    items: &[RujeExp],
    close: &str,
) -> fmt::Result {
    f.write_str(open)?;
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            f.write_str(" ")?;
        }
        write!(f, "{item}")?;
    }
    f.write_str(close)
}

impl From<RujeAtom> for RujeExp {
    fn from(value: RujeAtom) -> Self {
        RujeExp::Atom(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_each_expression_type() {
        let symbol = || RujeAtom::new_symbol("item").into();
        assert_eq!(fmt::format(format_args!("{}", symbol())), "item");
        assert_eq!(RujeExp::List(vec![symbol()]).to_string(), "(item)");
        assert_eq!(
            RujeExp::Vector(vec![symbol(), symbol()]).to_string(),
            "[item item]"
        );
        assert_eq!(
            RujeExp::Map(vec![(symbol(), symbol())]).to_string(),
            "{item item}"
        );
        assert_eq!(RujeExp::Set(vec![symbol()]).to_string(), "#{item}");
    }
}
