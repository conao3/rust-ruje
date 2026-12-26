use ruje::{
    core,
    reader::{ReadError, Reader},
    types::{RujeAtom, RujeExp},
};

fn read(input: &str) -> RujeExp {
    Reader::new(input).read().unwrap()
}

fn reject(input: &str) -> ReadError {
    Reader::new(input).read_next().unwrap_err()
}

#[test]
fn reads_all_collection_types_without_requiring_spaces_at_delimiters() {
    assert_eq!(read("( )"), RujeExp::List(vec![]));
    assert_eq!(read("[ , ]"), RujeExp::Vector(vec![]));
    assert_eq!(read("{; empty\n}"), RujeExp::Map(vec![]));
    assert_eq!(read("#{#_ 42}"), RujeExp::Set(vec![]));

    let input = r#"([α]{:key"値"}#{1,2})"#;
    assert_eq!(read(input).to_string(), r#"([α] {:key "値"} #{1 2})"#);
    assert_eq!(
        read("{a 1}"),
        RujeExp::Map(vec![(
            RujeAtom::new_symbol("a").into(),
            RujeAtom::Int(1).into()
        )])
    );
    assert_eq!(
        read("#{a 1}"),
        RujeExp::Set(vec![
            RujeAtom::new_symbol("a").into(),
            RujeAtom::Int(1).into()
        ])
    );
}

#[test]
fn reads_trivia_discards_and_sequential_forms() {
    let mut reader = Reader::new("; comment\r[α; in vector\n β #_ 7 γ],#_ #_ a b 3\t:foo ; tail");
    assert_eq!(reader.read_next().unwrap().unwrap().to_string(), "[α β γ]");
    assert_eq!(reader.read_next().unwrap(), Some(RujeAtom::Int(3).into()));
    assert_eq!(
        reader.read_next().unwrap(),
        Some(RujeAtom::new_keyword("foo").into())
    );
    assert_eq!(reader.read_next().unwrap(), None);

    let mut reader = Reader::new(" \t,; only trivia");
    assert!(reader.read_next().unwrap().is_none());
    assert!(reader
        .read()
        .unwrap_err()
        .downcast_ref::<ReadError>()
        .unwrap()
        .is_incomplete());
}

#[test]
fn reads_unicode_symbols_keywords_and_strings() {
    assert_eq!(read("計算"), RujeAtom::new_symbol("計算").into());
    assert_eq!(read(":名前/値"), RujeAtom::new_keyword("名前/値").into());
    assert_eq!(
        read(r#""雪🙂\"\\\n\t\r\b\f\u03bb""#),
        RujeAtom::String("雪🙂\"\\\n\t\r\u{0008}\u{000c}λ".into()).into()
    );
    assert_eq!(
        read("\"; not a comment\"").to_string(),
        "\"; not a comment\""
    );
    assert_eq!(read("\"a\nb\"").to_string(), r#""a\nb""#);
}

#[test]
fn rejects_malformed_keywords_without_requiring_a_namespace_resolver() {
    for input in [":", "::key", ":ns/", ":/key", ":ns/key/extra", ":key:"] {
        let error = reject(input);
        assert!(!error.is_incomplete(), "{input}: {error}");
        assert_eq!(error.span(), 0..input.len());
    }
}

#[test]
fn accepts_signed_integers_and_finite_decimal_floats() {
    assert_eq!(read("-9223372036854775808"), RujeAtom::Int(i64::MIN).into());
    assert_eq!(read("+9223372036854775807"), RujeAtom::Int(i64::MAX).into());
    for (lexeme, expected) in [
        ("+.5", 0.5),
        ("-2.", -2.0),
        ("1E-2", 0.01),
        ("5e+2", 500.0),
        ("123.456", 123.456),
    ] {
        assert_eq!(read(lexeme), RujeAtom::Float(expected).into());
    }
    for input in ["+", "-", ".", "λ2", "e2"] {
        assert_eq!(read(input), RujeAtom::new_symbol(input).into());
    }
    let RujeExp::Atom(RujeAtom::Float(zero)) = read("-0.0") else {
        panic!("expected a float");
    };
    assert!(zero.is_sign_negative());
    assert_eq!(RujeAtom::Float(1.0).to_string(), "1.0");
}

#[test]
fn malformed_and_out_of_range_numbers_are_errors() {
    for input in [
        "9223372036854775808",
        "-9223372036854775809",
        "1e+",
        "1e999",
        "2foo",
        "1.2.3",
    ] {
        assert!(!reject(input).is_incomplete(), "{input}");
    }
}

#[test]
fn reads_named_delimiter_and_unicode_characters() {
    for (lexeme, value) in [
        (r"\🙂", '🙂'),
        (r"\]", ']'),
        (r"\;", ';'),
        (r"\\", '\\'),
        (r"\u2603", '☃'),
        (r"\space", ' '),
        (r"\tab", '\t'),
        (r"\newline", '\n'),
        (r"\return", '\r'),
        (r"\backspace", '\u{0008}'),
        (r"\formfeed", '\u{000c}'),
    ] {
        let expected: RujeExp = RujeAtom::Character(value).into();
        assert_eq!(read(lexeme), expected);
        assert_eq!(read(&expected.to_string()), expected);
    }
    assert!(reject("\\").is_incomplete());
    assert!(!reject(r"\many").is_incomplete());
    assert!(!reject(r"\uD800").is_incomplete());
}

#[test]
fn quotes_strings_and_preserves_atom_types_on_print_read_round_trip() {
    for input in [
        r#"[(α :ns/値 -1) {"a\b\t\r\n\f\"\\\u0000🙂" \λ} #{-0.0 1.0 3e100}]"#,
        r#"[λ \u2003 \] \\ \; "a,b;c"]"#,
    ] {
        let form = read(input);
        assert_eq!(read(&form.to_string()), form);
    }
    assert_eq!(core::rep("(+ 1 2)").unwrap(), "(+ 1 2)");
}

#[test]
fn rejects_bad_escapes_with_precise_utf8_spans() {
    let input = r#""λ\🙂""#;
    let error = reject(input);
    assert_eq!(&input[error.span()], r"\🙂");
    assert_eq!((error.line(), error.column()), (1, 3));
    for input in [r#""\q""#, r#""\u12X4""#, r#""\uD800""#] {
        assert!(!reject(input).is_incomplete(), "{input}");
    }
    for input in ["\"abc", "\"abc\\", "\"\\u12"] {
        assert!(reject(input).is_incomplete(), "{input}");
    }
}

#[test]
fn reports_collection_errors_and_line_column_across_crlf() {
    let input = "[λ\r\n Ω}";
    let error = reject(input);
    assert_eq!(error.span(), 8..9);
    assert_eq!((error.line(), error.column()), (2, 3));
    assert_eq!(error.to_string(), "2:3: expected ']', found '}'");
    assert_eq!(reject("{:a}").to_string(), "1:4: map key has no value");
    assert_eq!(reject("{:a 1 :a 2}").span(), 6..8);
    assert_eq!(reject("#{1 1}").span(), 4..5);
    assert_eq!(reject("}").to_string(), "1:1: unexpected '}'");
    for input in ["(", "[a", "{:a 1", "#{a", "{:a"] {
        assert!(reject(input).is_incomplete(), "{input}");
    }
}

#[test]
fn normalizes_metadata_without_changing_the_expression_enum() {
    for (input, expected) in [
        ("^String x", "(with-meta x {:tag String})"),
        (r#"^"other" x"#, r#"(with-meta x {:tag "other"})"#),
        ("^:private [x]", "(with-meta [x] {:private true})"),
        ("^{:a 1} {:b 2}", "(with-meta {:b 2} {:a 1})"),
        (
            "^:outer ^:inner {}",
            "(with-meta (with-meta {} {:inner true}) {:outer true})",
        ),
    ] {
        assert_eq!(read(input).to_string(), expected);
    }
    assert!(reject("^").is_incomplete());
    assert!(reject("^:a").is_incomplete());
    for input in ["^true x", "^1 x", "^:a 1", "^:a nil"] {
        assert!(!reject(input).is_incomplete(), "{input}");
    }
}

#[test]
fn limits_nesting_and_rejects_unsupported_dispatch() {
    for input in ["(".repeat(150), "#_ ".repeat(150), "^:key ".repeat(150)] {
        assert!(reject(&input)
            .to_string()
            .contains("nesting limit exceeded"));
    }
    assert!(!reject("#🙂").is_incomplete());
}

#[test]
fn metadata_at_the_nesting_limit_round_trips_or_is_rejected() {
    let nest = |form: &str, depth: usize| "[".repeat(depth) + form + &"]".repeat(depth);
    for (form, deepest) in [
        ("^:a x", 125),
        ("^String x", 125),
        (r#"^"s" x"#, 125),
        ("^{:a true} x", 125),
        ("^{} x", 126),
    ] {
        let accepted = read(&nest(form, deepest));
        assert_eq!(read(&accepted.to_string()), accepted, "{form}");
        let error = reject(&nest(form, deepest + 1));
        assert!(error.to_string().contains("nesting limit exceeded"));
        assert!(!error.is_incomplete(), "{form}");
    }
    let error = reject(&nest("^:a x", 126));
    assert_eq!(error.span(), 127..129);
}

#[test]
fn detects_integer_duplicates_only_among_keys_and_members() {
    assert_eq!(reject("#{x 1 +1}").span(), 6..8);
    assert_eq!(reject("{1 0 x 0 +1 0}").span(), 9..11);
    assert_eq!(reject("#{1 [1] [1]}").span(), 8..11);
    for input in ["{1 2 2 3 4 2}", "#{1 1.0 [1] x}", "#{1 #{1} {1 1}}"] {
        assert_eq!(read(input).to_string(), input);
    }
    // Cross the size at which integer lookup switches from scanning to an index.
    for count in [31, 32, 33, 100] {
        let members: String = (0..count).map(|n| format!("{n} ")).collect();
        let entries: String = (0..count).map(|n| format!("{n} 0 ")).collect();
        for duplicate in [0, count / 2, count - 1] {
            let set = format!("#{{x {members}+{duplicate}}}");
            assert_eq!(&set[reject(&set).span()], format!("+{duplicate}"));
            let map = format!("{{x 0 {entries}+{duplicate} 0}}");
            assert_eq!(&map[reject(&map).span()], format!("+{duplicate}"));
        }
        read(&format!("#{{x {members}{count} 0.0}}"));
        read(&format!("{{x 0 {entries}{count} 0 0.0 0}}"));
    }
}
