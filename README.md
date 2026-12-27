<p align="center"><img src="docs/assets/banner.png" alt="ruje: An experimental Clojure reader and REPL in Rust, with no evaluation yet" width="880"></p>
<p align="center"><strong>An experimental Clojure reader and REPL in Rust, with no evaluation yet</strong></p>
<p align="center"><a href="https://crates.io/crates/ruje"><img src="https://img.shields.io/crates/v/ruje" alt="crates.io"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/conao3/rust-ruje" alt="License"></a> <a href="https://github.com/conao3/rust-ruje/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-ruje?style=flat" alt="GitHub stars"></a></p>
<p align="center"><a href="#quick-start">Quick start</a> | <a href="#supported-syntax">Supported syntax</a> | <a href="#license">License</a></p>
<h1>ruje</h1>

Building Clojure tooling in Rust requires a reader that handles Clojure's literal syntax, metadata, discard forms, and accurate source spans. `ruje` is an experimental Clojure reader and read-print loop in Rust that parses input forms, echoes the read structures directly, and reports line, column, and byte-span diagnostics distinguishing incomplete input from syntax errors.

## Quick start

Install `ruje` (`v0.1.0`) from crates.io and start the read-print loop:

```bash
cargo install ruje
ruje
```

Forms entered at the prompt are parsed and printed back as read values (evaluation is outside the current scope):

```clojure
user=> (+ 1 2)
(+ 1 2)

user=> {:a [1 #_ignored 2] :b #{:x :y}}
{:a [1 2] :b #{:x :y}}

user=> ^:private foo
(with-meta foo {:private true})
```

You can also embed the reader directly in Rust code:

```rust
use ruje::Reader;

let mut reader = Reader::new("(+ 1 2)");
while let Some(form) = reader.read_next()? {
    println!("{form}");
}
```

## Supported syntax

| Feature | Details |
| --- | --- |
| Scalars | Symbols, qualified keywords, `i64` integers, `f64` floats, strings, and characters with `\u` escapes |
| Collections | Lists `(...)`, vectors `[...]`, maps `{...}`, and sets `#{...}` |
| Whitespace and comments | Commas treated as whitespace, `;` line comments, and `#_` form discard |
| Metadata | Reader metadata expanded into `(with-meta ...)` forms |
| Diagnostics | Line/column positions and byte spans, separating incomplete input from invalid syntax |

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
Copyright (c) conao3.
