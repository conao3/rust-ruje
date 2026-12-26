# Stage 1 audit

All seven source files and both integration test files are in the audit.json inventory.
All 18 tests have observable failure conditions. The display unit test constructs
the AST directly, so a matching parser and printer mistake cannot mask a wrong
delimiter there. The CLI tests check actual child exit status and output.
No purge candidates, fixed sleeps or comments that merely restate code were found.

## S1. Metadata expansion can break print and read round trips

At src/reader.rs lines 395-435 the keyword spec and target fit at depth 127.
The generated map places its key at depth 128, which the depth guard rejects.
From a release build, reproduce with the following pipeline.

```sh
python3 -c 'print("[" * 126 + "^:a x" + "]" * 126)' | target/release/ruje | target/release/ruje
```

The first process prints a form containing `(with-meta x {:a true})` and exits 0.
The second exits 1 with `Error: 1:141: reader nesting limit exceeded`.
Check the normalized depth at the boundary before promising round trips.
Keep the recursion guard.

## S2. Unreachable EOF fallback

The private read_form EOF arm at src/reader.rs line 228 has no current caller
that can reach it. read_next maps over Some at line 115, form_after_trivia
returns early on EOF, and read_collection handles EOF before line 275.
The arm provides defensive coverage if a new caller omits the check.

## S3. Repeated buffer cleanup

At src/main.rs lines 45-48 and 60-63, normal exhaustion and hard errors both
advance origin, clear the buffer, reset pending and break. Only hard errors
emit diagnostics and set had_error. Incomplete forms must retain their suffix.

## S4. Compatibility wrappers

At src/core.rs lines 10-16, eval is identity and print wraps an infallible
string conversion in a Result. Both belong to the public read-eval-print
interface. Removing either would break callers. Keep both pending API review.

The four findings require independent review. No deletions are proposed for tests.
