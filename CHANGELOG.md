# Changelog

## [0.2.0] - 2026-12-10

### Changed

- The pauses happen only when the output is a terminal. When it is
  piped or saved, the input is copied unchanged and at once, like
  `cat`.
- The published package holds only what building needs (about 10 KB,
  from 746 KB): the README's gif, a video, and the sample texts are no
  longer downloaded by `cargo install`.

### Fixed

- A line that is not UTF-8 no longer ends the output silently; on a
  terminal it is shown with U+FFFD, and the rest of the file follows.
- A read error, such as giving a directory, is reported with the file
  name and exit status 1. A directory used to read as an empty file.
- The pause after each line now happens.
- A broken pipe (e.g., `readr file | head`) stops quietly with exit
  status 0 instead of an error.
- No newline is added after a last line that has none.
- `--version` works, and `--help` describes the program.
- The unused `cargo-release` dependency is gone, so `cargo install`
  compiles 36 crates instead of 255. `Cargo.lock` is published and
  tested, so `cargo install --locked` builds the tested versions.

### Added

- Prebuilt binaries for Linux, macOS (Intel and Apple Silicon), and
  Windows are attached to each GitHub release.

## [0.1.0] - 2025-02-28

Initial release.
