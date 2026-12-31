// What a parser costs on a file of what a program wrote, with no
// screen behind it: every call lands in a keeper that only counts.
// `vte` is the parser Flux uses today and the line to beat; the
// core's own is timed beside it as it is built. The counts are the
// answer, and every way must give the same ones for the same file. It
// reads a clock, so it is an example and no test. The instructions it
// ran are counted from outside (`scripts/bench-parser.sh`), less
// those of a run that parses nothing.
//
//   cargo run -p flux-core-parser --release --example bench -- FILE WAY [BYTES_A_READ]

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use flux_core_judge::{Counted, Heard, Old, as_a_pty_gives};

// The most a read of a PTY gives on a Mac.
const BYTES_A_READ: usize = 1024;
const VTE: &str = "vte";
// Reads the file and parses nothing: what the program costs before
// its work begins, to be taken off the others' counts.
const NOTHING: &str = "nothing";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let (Some(file), Some(way)) = (args.next(), args.next()) else {
        return usage("a file and a way are both needed");
    };
    let bytes_a_read = match args.next().map(|named| named.parse::<usize>()) {
        None => BYTES_A_READ,
        Some(Ok(named)) if named > 0 => named,
        Some(_) => return usage("the bytes a read is not a whole number, or is nought"),
    };
    let written = match fs::read(&file) {
        Ok(written) => as_a_pty_gives(&written),
        Err(error) => return usage(&format!("{file} could not be read: {error}")),
    };

    let began = Instant::now();
    let Some(counted) = parsed(&way, &written, bytes_a_read) else {
        return usage(&format!("`{way}` is no way to parse"));
    };
    let took = began.elapsed();
    say(&format!(
        "{way}: {} bytes in reads of {bytes_a_read}, {} characters, {} calls, {:.2} ms",
        written.len(),
        counted.characters,
        counted.calls,
        took.as_secs_f64() * 1_000.0_f64
    ));
    ExitCode::SUCCESS
}

fn parsed(way: &str, written: &[u8], bytes_a_read: usize) -> Option<Counted> {
    let reads = written.chunks(bytes_a_read);
    if way == NOTHING {
        return Some(Counted::default());
    }
    if way == VTE {
        let mut old = Old::new();
        let mut heard = Heard(Counted::default());
        for read in reads {
            old.read(read, &mut heard);
        }
        return Some(heard.0);
    }
    None
}

#[expect(
    clippy::print_stdout,
    reason = "an example run by hand, whose one result is the line it prints"
)]
fn say(line: &str) {
    println!("{line}");
}

#[expect(
    clippy::print_stderr,
    reason = "an example run by hand: what was wrong with how it was run"
)]
fn usage(wrong: &str) -> ExitCode {
    eprintln!("bench: {wrong}\nbench FILE WAY [BYTES_A_READ], where WAY is vte or nothing");
    ExitCode::FAILURE
}
