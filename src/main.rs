use anyhow::{Context, Result};
use clap::Parser;
use std::{
    fs::File,
    io::{self, BufRead, BufReader, IsTerminal, Write},
    process::ExitCode,
};
use tokio::time::{Duration, sleep};

#[derive(Debug, Parser)]
#[command(author, version)]
/// Prints a file one character at a time, slowly enough to read along
struct Args {
    /// Input file or "-" for STDIN
    #[arg()]
    file: String,

    /// Go slower
    #[arg(short, long)]
    slow: bool,

    /// Go faster
    #[arg(short, long, conflicts_with = "slow")]
    fast: bool,
}

// --------------------------------------------------
#[tokio::main]
async fn main() -> ExitCode {
    match run(Args::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        // The reader went away (e.g., piped into `head`): stop quietly
        Err(e) if is_broken_pipe(&e) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}

// --------------------------------------------------
async fn run(args: Args) -> Result<()> {
    let input = open(&args.file).with_context(|| args.file.clone())?;
    let stdout = io::stdout();

    // Only someone watching a terminal can read along. Otherwise the
    // input is copied unchanged and at once, as `cat` would.
    let pace = stdout.is_terminal().then_some(if args.fast {
        0.5
    } else if args.slow {
        2.
    } else {
        1.
    });

    let mut out = io::BufWriter::new(stdout.lock());
    read_along(input, &mut out, pace, &args.file).await
}

// --------------------------------------------------
/// Copies the input to the output a line at a time. With a pace, writes
/// one character at a time and waits after each for `pause(c) * pace`;
/// bytes that are not UTF-8 are shown as U+FFFD. Without a pace, the
/// bytes are copied unchanged. Read errors name the file.
async fn read_along(
    mut input: impl BufRead,
    out: &mut impl Write,
    pace: Option<f64>,
    filename: &str,
) -> Result<()> {
    let mut line = Vec::new();
    loop {
        line.clear();
        // The line keeps its "\n", so the pause after it happens too
        let bytes = input
            .read_until(b'\n', &mut line)
            .with_context(|| filename.to_string())?;
        if bytes == 0 {
            break;
        }

        match pace {
            None => out.write_all(&line)?,
            Some(pace) => {
                for c in String::from_utf8_lossy(&line).chars() {
                    write!(out, "{c}")?;
                    out.flush()?;
                    sleep(Duration::from_millis((pause(c) * pace) as u64))
                        .await;
                }
            }
        }
    }

    out.flush()?;
    Ok(())
}

// --------------------------------------------------
/// Milliseconds to wait after a character, at normal speed
fn pause(c: char) -> f64 {
    if ".!?\n".contains(c) {
        // Longer pause at ending punctuation and line ends
        500.
    } else if ",:;".contains(c) {
        // Shorter pause for breath markers
        200.
    } else {
        // Default pause
        50.
    }
}

// --------------------------------------------------
fn open(filename: &str) -> io::Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

// --------------------------------------------------
/// Whether an error, possibly with context added, is a broken pipe
fn is_broken_pipe(err: &anyhow::Error) -> bool {
    err.chain().any(|e| {
        e.downcast_ref::<io::Error>()
            .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
    })
}

// --------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{pause, read_along};
    use std::io::{self, Cursor};
    use tokio::time::Instant;

    async fn paced(input: &[u8], pace: Option<f64>) -> (Vec<u8>, u128) {
        let mut out = vec![];
        let start = Instant::now();
        read_along(Cursor::new(input.to_vec()), &mut out, pace, "test")
            .await
            .unwrap();
        (out, start.elapsed().as_millis())
    }

    #[test]
    fn test_pause() {
        for c in ['.', '!', '?', '\n'] {
            assert_eq!(pause(c), 500.);
        }
        for c in [',', ':', ';'] {
            assert_eq!(pause(c), 200.);
        }
        for c in ['a', ' ', '\r', 'é'] {
            assert_eq!(pause(c), 50.);
        }
    }

    // The clock is paused, so sleeps take no real time and the elapsed
    // time is exactly the sum of the pauses.
    #[tokio::test(start_paused = true)]
    async fn test_pauses_at_line_ends() {
        // 8 letters and 8 line ends; 0.1.0 never paused at a line end
        let (out, ms) = paced(b"a\nb\nc\nd\ne\nf\ng\nh\n", Some(1.)).await;
        assert_eq!(out, b"a\nb\nc\nd\ne\nf\ng\nh\n");
        assert_eq!(ms, 8 * (50 + 500));

        let (_, ms) = paced(b"a, b.\n", Some(2.)).await;
        assert_eq!(ms, 2 * (50 + 200 + 50 + 50 + 500 + 500));
        let (_, ms) = paced(b"a, b.\n", Some(0.5)).await;
        assert_eq!(ms, (50 + 200 + 50 + 50 + 500 + 500) / 2);
    }

    #[tokio::test(start_paused = true)]
    async fn test_paced_output() {
        // No newline is added at the end
        assert_eq!(paced(b"x", Some(1.)).await, (b"x".to_vec(), 50));
        assert_eq!(paced(b"", Some(1.)).await, (vec![], 0));
        // Line endings are kept as they are
        assert_eq!(paced(b"a\r\nb", Some(1.)).await.0, b"a\r\nb");
        // A line that is not UTF-8 is shown, and the rest still is
        assert_eq!(
            paced(b"ab\n\xff\ncd\n", Some(1.)).await.0,
            "ab\n\u{fffd}\ncd\n".as_bytes()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn test_unpaced_output() {
        // Bytes are copied unchanged, at once
        let input = b"ab\n\xff\r\ncd";
        assert_eq!(paced(input, None).await, (input.to_vec(), 0));
    }

    // A read error names the file
    #[tokio::test]
    async fn test_read_error() {
        struct Failing;
        impl io::Read for Failing {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("boom"))
            }
        }
        let mut out = vec![];
        let err = read_along(io::BufReader::new(Failing), &mut out, None, "f")
            .await
            .unwrap_err();
        assert_eq!(format!("{err:#}"), "f: boom");
    }
}
