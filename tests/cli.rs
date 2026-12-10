use anyhow::Result;
use assert_cmd::Command;
use predicates::prelude::*;
use std::{
    fs,
    io::Write,
    process::{self, Stdio},
};

const PRG: &str = "readr";

// The tests' output is a pipe, not a terminal, so readr copies the input
// unchanged and without pauses.
fn same_as_input(args: &[&str], file: &str) -> Result<()> {
    let expected = fs::read(file)?;
    let output = Command::cargo_bin(PRG)?.args(args).output()?;
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, expected);
    Ok(())
}

// --------------------------------------------------
#[test]
fn copies_files() -> Result<()> {
    for file in [
        "assets/after.txt",
        "assets/banish.txt",
        "assets/if.txt",
        "assets/wild-nights.txt",
        "tests/inputs/crlf.txt",
    ] {
        same_as_input(&[file], file)?;
        same_as_input(&["--slow", file], file)?;
    }
    Ok(())
}

// --------------------------------------------------
// 0.1.0 stopped at the first line that was not UTF-8, with exit 0
#[test]
fn not_utf8() -> Result<()> {
    same_as_input(&["tests/inputs/not-utf8.txt"], "tests/inputs/not-utf8.txt")
}

// --------------------------------------------------
// 0.1.0 added a newline at the end
#[test]
fn no_newline_added() -> Result<()> {
    same_as_input(
        &["tests/inputs/no-newline.txt"],
        "tests/inputs/no-newline.txt",
    )
}

// --------------------------------------------------
#[test]
fn stdin() -> Result<()> {
    let input = fs::read("assets/if.txt")?;
    Command::cargo_bin(PRG)?
        .arg("-")
        .write_stdin(input.clone())
        .assert()
        .success()
        .stdout(input);
    Ok(())
}

// --------------------------------------------------
// 0.1.0 printed nothing and exited 0. (On Windows a directory cannot be
// opened at all, which was already an error.)
#[cfg(unix)]
#[test]
fn dies_directory() -> Result<()> {
    Command::cargo_bin(PRG)?
        .arg("tests")
        .assert()
        .failure()
        .code(1)
        .stdout("")
        .stderr(predicate::str::starts_with("tests: Is a directory"));
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_missing_file() -> Result<()> {
    Command::cargo_bin(PRG)?
        .arg("no-such-file.txt")
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::starts_with("no-such-file.txt: "));
    Ok(())
}

// --------------------------------------------------
#[test]
fn version() -> Result<()> {
    Command::cargo_bin(PRG)?
        .arg("--version")
        .assert()
        .success()
        .stdout(format!("readr {}\n", env!("CARGO_PKG_VERSION")));
    Ok(())
}

// --------------------------------------------------
// The reader goes away (as with `| head`): readr stops quietly. 0.1.0
// printed "Broken pipe (os error 32)" and exited 1.
#[test]
fn broken_pipe() -> Result<()> {
    let mut child = process::Command::new(env!("CARGO_BIN_EXE_readr"))
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Close the reading end before readr writes anything
    drop(child.stdout.take());

    // Far more than a pipe holds, so a write must fail
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        let line = "All work and no play makes Jack a dull boy.\n";
        // readr may stop reading first; that is fine
        let _ = stdin.write_all(line.repeat(100_000).as_bytes());
    });

    let output = child.wait_with_output()?;
    writer.join().unwrap();
    assert!(output.status.success(), "{:?}", output.status);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    Ok(())
}
