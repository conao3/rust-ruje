# Stage 2 independent disproof

Reviewed `d81c076b5c8fce0205be671801d80e2bd12c9e14`. Only the six audit files differ from the baseline. The four IDs in `audit.json` yield two survivors, one disproved cleanup and one API veto. The timing notes are separate.

## S1 survived | Metadata round trip

`Reader::read_form` checks depth before dispatch. With 126 enclosing vectors, `^:a x` begins at depth 126. Both operands are legal at 127. In `src/reader.rs:396-435`, normalization synthesizes a map without parsing its entries. Display in `src/types/exp.rs` emits `(with-meta x {:a true})`. Reading that list places the map at 127 and its first key at 128, rejected by `depth_guard`. The 126 brackets and 14 characters before the key explain column 141.

The same extra level applies to symbol and string tags. An explicit nonempty metadata map already pays that cost on input. An empty map has no child to check. Preserve the recursion guard and valid shallower forms. The metadata and nesting tests in `tests/reader.rs` exercise these behaviors separately.

## S2 survived | Unreachable outer EOF arm only

All calls to private `read_form` in `src/reader.rs` require a character.

- Line 115 uses `Option::map` after skipping trivia.
- Line 197 follows an early return on `None`, including required forms after discards or metadata.
- Line 275 follows a match that exits on EOF and closing delimiters.

No path consumes input between that check and the outer match. The depth guard only peeks. This proves line 228 dead today. Rust still requires exhaustive handling of `Option`. Avoid a panic or broad rewrite just to remove the fallback. The inner EOF after consuming `#` is reachable. Keep the distinct `read`, `read_next` and incomplete collection behavior covered by the reader tests.

## S3 disproved | Buffer reset

At `src/main.rs:42-64`, exhaustion and hard errors both consume the buffer. Only the latter writes a diagnostic and records failure. Incomplete input advances by the prefix and retains the suffix and pending error. A common unconditional reset would lose multiline input. The REPL tests check recovery, positions and single emission. No bug or measurable gain justifies factoring four lines.

## S4 vetoed | Public functions

`src/lib.rs` exports `core`. In `src/core.rs:10-19`, `rep` calls both `eval` and `print` with error propagation. The reader round-trip test exercises `rep`. The CLI uses Display directly, which says nothing about downstream library imports. Retain both by-value Result APIs and every symbol, re-export, variant and trait in the surface inventory.

## Supplemental evidence

- **10wh.md** survives for the recorded workload only. The scans at `src/reader.rs:281,291` make 71,994,000 comparisons for 12,000 unique integers. Recomputing all ten A/B pairs gives second-smallest ratios of 28.7525x for sets and 11.7054x for maps. Even fastest A divided by slowest B exceeds 21x and 7x respectively. Fixed order can bias timings. The prototype is absent, so this verifies the recorded ratios only. Derived PartialEq distinguishes integers from floats but equates parsed integer spellings such as +1 and 1. Any private index must check only map keys and set members, retain ordered vectors and structural checks for other variants, and preserve duplicate spans. Extra memory scales with unique integers. No general speedup claim.
- **ci-wins.md** does not establish a workflow win. The isolated 4.799 s install omits overlap and runner state. Neither the full job nor cache overhead has paired measurements. Leave CI and the actions lock alone.
- All 18 tests have observable assertions or failure paths. No sleep appears in source or tests. The REPL child receives piped input and waits for EOF. No timeout or cancellation victim sleep is eligible for shortening.

## Independent checks

Rust 1.100.1 passed all 18 tests with `cargo test --locked` and built with `cargo build --locked --release`. I piped each form through the release CLI and fed successful stdout back into it. For each row, wrap the form in the indicated number of vector pairs.

| Form | 125 | 126 | 127 |
| --- | --- | --- | --- |
| `^:a x`, `^String x`, `^"s" x` | stable | exit 0 then 1 at 1:141 | rejected on input |
| `^{:a true} x` | stable | rejected on input | rejected on input |
| `^{} x` | stable | stable | rejected on input |

A lone `#`, `[`, `^` and `#_` each produced a distinct EOF diagnostic. Comment-only input exited silently. The baseline rejected `#{1 +1}` at 1:5 and preserved `#{1 1.0 [1] x}`.
