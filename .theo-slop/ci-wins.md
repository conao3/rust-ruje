# CI execution time

One opportunity in .github/workflows/ci.yml is to install the pinned toolchain
with the minimal profile plus rustfmt and clippy. Read the channel from
rust-toolchain.toml and set RUSTUP_TOOLCHAIN explicitly for subsequent steps
to avoid pulling the development components back in.

In Codex Cloud with Rust 1.100.1 minimal plus rustfmt and clippy, formatting,
lint, tests and the release build all pass. The additional
`time rustup component add rust-src rust-analyzer` costs 4.799 seconds wall
on a cold component install. This measures avoidable work in isolation.
Parallel downloads, cache state and network speed affect the actual saving
on GitHub runners. Queue time is excluded.

There is no Cargo cache. With only anyhow as a dependency and a 1.006 second
release build including compilation, cache restore and upload need separate
measurement before adding a cache. CI uses no Nix or source-built tools.
Two build jobs and two test threads are configured. Lint, debug tests and
release compilation serve distinct purposes. PR cancellation by ref and a
20 minute timeout are present. The sole action uses actions/checkout@v7.0.1.

Documentation only. WORKFLOW_ACTIONS_LOCK_NEEDED: no
