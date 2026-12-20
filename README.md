<p align="center"><img src="docs/assets/banner.png" alt="ruje: An experimental Clojure reader and REPL in Rust, with no evaluation yet" width="880"></p>
<p align="center"><strong>An experimental Clojure reader and REPL in Rust, with no evaluation yet</strong></p>
<p align="center"><a href="https://github.com/conao3/rust-ruje/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-ruje?style=flat" alt="GitHub stars"></a></p>
<p align="center"><a href="#features">Features</a> | <a href="#getting-started">Getting Started</a> | <a href="#development">Development</a> | <a href="#license">License</a></p>

# ruje

Ruje reads a subset of Clojure forms and prints them back. It does not evaluate expressions, so a form like `(+ 1 2)` is printed as written rather than reduced to `3`.

## Features

- Symbols, literal keywords (including `:ns/name`), signed decimal `i64` integers, and finite decimal `f64` floats with optional exponents.
- UTF-8 strings and characters, with named characters and four-digit Unicode scalar escapes (`\u03bb`).
- Lists `()`, vectors `[]`, maps `{}`, and sets `#{}`. Odd map arity and duplicate keys or set members with identical parsed structure are errors.
- Comma whitespace, `;` line comments, and `#_` form discards.
- Metadata prefixes, represented as ordinary `(with-meta form metadata-map)` lists rather than applied at runtime. For example, `^:private value` prints as `(with-meta value {:private true})`.
- Syntax errors report line and column; library callers can also inspect the UTF-8 byte span and distinguish incomplete input from invalid syntax.
- The REPL reads multiple forms, including forms spanning several lines.

Ruje does not resolve `::` keywords, implement Clojure's full numeric tower or literal syntax, or support other dispatch forms. It preserves collection input order and does not implement Clojure runtime equality.

## Getting Started

Use Rust and Cargo (tested with 1.88; the checked-in lockfile uses format 4).

```sh
cargo run --locked
```

In a terminal, `...>` shows that the reader is waiting for the rest of the form. Use EOF (Ctrl+D on Unix) to leave.

```text
Welcome to Ruje!
ruje> [1
...>  :名 "雪"]
[1 :名 "雪"]
ruje> (+ 1 2)
(+ 1 2)
```

Piped input gets forms on standard output, without prompts. A syntax error goes to standard error; the reader continues with the next line, and piped runs exit with a nonzero status if any syntax error occurred.

```sh
printf '%s\n' '; a comment' '[:name "ruje"] #{1 2}' | cargo run --quiet --locked
```

## Library

Use `Reader::read_next` to read successive forms until it returns `None`. The original `Reader::read`, `core::read`, and `core::rep` still read one form and return an error if there is no form.

```rust
use ruje::reader::Reader;

fn main() -> Result<(), ruje::reader::ReadError> {
    let mut reader = Reader::new("[:name \"ruje\"] :next");
    assert_eq!(reader.read_next()?.unwrap().to_string(), "[:name \"ruje\"]");
    assert_eq!(reader.read_next()?.unwrap().to_string(), ":next");
    assert!(reader.read_next()?.is_none());
    Ok(())
}
```

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

To work without network access, add `--offline` to the Cargo build, lint, and test commands once the dependencies are cached.

## License

Apache-2.0
