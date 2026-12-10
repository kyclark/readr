# File reader in async Rust

## Install

With Cargo:

```
$ cargo install readr
```

Or, without a Rust toolchain, download a prebuilt binary for Linux,
macOS, or Windows from the
[GitHub releases](https://github.com/kyclark/readr/releases).

## Usage

This program will print each character of input (from a file or STDIN) to the screen at a speed that will allow you to read along.
You can use the `-s|--slow` or `-f|--fast` flags to slow it down or speed it up.

The pauses happen only when the output is a terminal.
When the output is piped or saved, nobody is reading along, so `readr` copies the input unchanged and at once, like `cat`.

```
$ readr -h
Prints a file one character at a time, slowly enough to read along

Usage: readr [OPTIONS] <FILE>

Arguments:
  <FILE>  Input file or "-" for STDIN

Options:
  -s, --slow     Go slower
  -f, --fast     Go faster
  -h, --help     Print help
  -V, --version  Print version
```

Here it is at normal speed:

<img src="https://raw.githubusercontent.com/kyclark/readr/main/assets/example.gif" width=400>

I wrote this to explore `async` programming.

## Author

Ken Youens-Clark <kyclark@gmail.com>
