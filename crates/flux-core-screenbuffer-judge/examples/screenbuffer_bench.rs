// What the parser and a screen behind it cost on a file of what a
// program wrote. The library's screen is the one Flux uses today and
// the line to beat; the core's own is timed beside it as it is
// built. Every way must end with the same screen for the same file:
// the sum printed says so. It reads a clock, so it is an example and
// no test. The instructions it ran are counted from outside
// (`scripts/bench-screenbuffer.sh`), less those of a run that does nothing.
//
//   cargo run -p flux-core-screenbuffer-judge --release --example screenbuffer_bench -- FILE WAY [BYTES_A_READ]

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use flux_core_judge::as_a_pty_gives;
use flux_core_screenbuffer_judge::{COLUMNS, Core, Library, ROWS};

// The most a read of a PTY gives on a Mac.
const BYTES_A_READ: usize = 1024;
const LIBRARY: &str = "library";
const CORE: &str = "core";
// Reads the file and does nothing with it: what the program costs
// before its work begins, to be taken off the others' counts.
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
    let Some(sum) = shown(&way, &written, bytes_a_read) else {
        return usage(&format!("`{way}` is no way to show a file"));
    };
    let took = began.elapsed();
    say(&format!(
        "{way}: {} bytes in reads of {bytes_a_read}, {sum:016x} seen, {:.2} ms",
        written.len(),
        took.as_secs_f64() * 1_000.0_f64
    ));
    ExitCode::SUCCESS
}

fn shown(way: &str, written: &[u8], bytes_a_read: usize) -> Option<u64> {
    let reads = written.chunks(bytes_a_read);
    if way == NOTHING {
        return Some(0);
    }
    if way == LIBRARY {
        let mut library = Library::new(COLUMNS, ROWS);
        for read in reads {
            library.read(read);
        }
        return Some(library.sum());
    }
    if way == CORE {
        let mut core = Core::new(COLUMNS, ROWS);
        for read in reads {
            core.read(read);
        }
        return Some(core.sum());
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
    eprintln!(
        "screenbuffer_bench: {wrong}\nscreenbuffer_bench FILE WAY [BYTES_A_READ], where WAY is library, core or nothing"
    );
    ExitCode::FAILURE
}
