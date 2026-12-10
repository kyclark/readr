# readr

Prints a file one character at a time, pausing after each, so it can
be read along as it appears. Written to explore async Rust (tokio).
Everything is in `src/main.rs`; there is no library.

## Behavior

- The pauses happen only when stdout is a terminal (the user's choice:
  nobody reads along with a pipe). Otherwise the input is copied
  byte for byte and at once, like `cat`. Both paths go through
  `read_along()`; `pace` is `None` for a pipe.
- Input is read as bytes a line at a time with the `\n` kept, so the
  pause after a line end happens and no newline is added. On a
  terminal, bytes that are not UTF-8 are shown as U+FFFD.
- `pause()` gives the milliseconds after a character at normal speed;
  `--slow` doubles and `--fast` halves them.
- A read error names the file and exits 1. A broken pipe stops quietly
  with exit 0 (`is_broken_pipe`).

## Development

- `cargo test` runs the unit tests in `src/main.rs` and the CLI tests
  in `tests/cli.rs`. The CLI tests' stdout is a pipe, so they test the
  unpaced path. The unit tests run the paced path on tokio's paused
  clock (`start_paused`, from the dev-only `test-util` feature): sleeps
  take no real time, and the elapsed time is exactly the sum of the
  pauses. rust-analyzer may flag `start_paused` if it does not enable
  dev features; `cargo test` compiles it.
- To check the paced path for real, run it on a terminal, or under
  `script -q /dev/null readr FILE`.
- `.gitattributes` keeps `tests/inputs` byte for byte; without it, git
  on Windows converts it to `\r\n` and the tests fail.
- CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, then tests,
  clippy (`-D warnings`), and `cargo install --locked` on Linux, macOS,
  and Windows. Run `cargo fmt` (80 columns, `rustfmt.toml`) and
  `cargo clippy --all-targets -- -D warnings` before committing.
- `Cargo.lock` is committed; use `--locked` so it is what gets tested.
- The package holds only `src/`, the README, LICENSE, and `Cargo.lock`
  (`include` in `Cargo.toml`); check with `cargo package --list`. The
  README's gif is linked by absolute URL so crates.io shows it.
- The README's help text is real output; update it when the options
  change.

## Releases

Read `RELEASING.md` before changing the version, tags, or
`.github/workflows/`. Pushing a `vX.Y.Z` tag runs `release.yml`, which
publishes to crates.io and creates the GitHub release with binaries;
commits to `main` publish nothing. A release needs a matching
`CHANGELOG.md` entry, or the workflow stops. Do not push tags or run
`cargo publish` without the user's explicit go-ahead: crates.io never
allows a version to be re-uploaded.
