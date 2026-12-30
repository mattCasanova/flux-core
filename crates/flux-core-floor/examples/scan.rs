// The floor under any parser: what it costs to find each run of text,
// each control and each sequence in a flood, with no screen at all.
// Run with one of the scan's own ways, or with `vte`, the parser Flux
// uses today, counting the same things: `vte` by its own calls, and
// `vte-ansi` through the layer that turns those into a screen's. It
// reads a clock, so it is an example and no test. The instructions it
// ran are counted from outside (`scripts/bench-floor.sh`), less
// those of a run that scans nothing.
//
//   cargo run -p flux-core-floor --release --example scan -- FILE WAY [BYTES_A_READ]

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use flux_core_floor::{Found, Scan, Way};
use vte::ansi::{Attr, Handler, Processor};
use vte::{Params, Parser, Perform};

// The most a read of a PTY gives on a Mac.
const BYTES_A_READ: usize = 1024;
const VTE: &str = "vte";
const VTE_ANSI: &str = "vte-ansi";
// Reads the file and scans nothing: what the program costs before
// its work begins, to be taken off the others' counts.
const NOTHING: &str = "nothing";

#[derive(Default)]
struct Counted(Found);

impl Perform for Counted {
    fn print(&mut self, character: char) {
        if character.is_ascii() {
            self.0.text += 1;
        } else {
            self.0.beyond_ascii += 1;
        }
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => self.0.line_feeds += 1,
            b'\r' => self.0.carriage_returns += 1,
            _ => self.0.other_controls += 1,
        }
    }

    fn csi_dispatch(&mut self, params: &Params, _: &[u8], _: bool, _: char) {
        self.0.sequences += 1;
        for number in params.iter().flatten() {
            self.0.numbers += usize::from(*number);
        }
    }

    fn esc_dispatch(&mut self, _: &[u8], _: bool, _: u8) {
        self.0.sequences += 1;
    }

    fn osc_dispatch(&mut self, _: &[&[u8]], _: bool) {
        self.0.strings += 1;
    }
}

// A screen that does nothing but count: what the layer above `vte`
// costs before a screen has done any work. It is told of a color
// as one call a number, so those are counted as sequences.
impl Handler for Counted {
    fn input(&mut self, character: char) {
        self.print(character);
    }

    fn linefeed(&mut self) {
        self.0.line_feeds += 1;
    }

    fn carriage_return(&mut self) {
        self.0.carriage_returns += 1;
    }

    fn terminal_attribute(&mut self, _: Attr) {
        self.0.sequences += 1;
    }
}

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
    let Some(found) = scanned(&way, &written, bytes_a_read) else {
        return usage(&format!("`{way}` is no way to scan"));
    };
    let took = began.elapsed();
    say(&format!(
        "{way}: {} bytes in reads of {bytes_a_read}, {found:?}, {:.2} ms",
        written.len(),
        took.as_secs_f64() * 1_000.0_f64
    ));
    ExitCode::SUCCESS
}

fn scanned(way: &str, written: &[u8], bytes_a_read: usize) -> Option<Found> {
    let reads = written.chunks(bytes_a_read);
    if way == NOTHING {
        return Some(Found::default());
    }
    if way == VTE {
        let mut parser = Parser::new();
        let mut counted = Counted::default();
        for read in reads {
            parser.advance(&mut counted, read);
        }
        return Some(counted.0);
    }
    if way == VTE_ANSI {
        let mut processor: Processor = Processor::new();
        let mut counted = Counted::default();
        for read in reads {
            processor.advance(&mut counted, read);
        }
        return Some(counted.0);
    }
    let mut scan = Scan::new(Way::named(way)?);
    for read in reads {
        scan.read(read);
    }
    Some(scan.found())
}

// A file holds what a program wrote, and a terminal is fed what a PTY
// made of it: a carriage return before each line feed.
fn as_a_pty_gives(written: &[u8]) -> Vec<u8> {
    let mut given = Vec::with_capacity(written.len() + written.len() / 8);
    for line in written.split_inclusive(|byte| *byte == b'\n') {
        match line.split_last() {
            Some((b'\n', before)) => {
                given.extend_from_slice(before);
                given.extend_from_slice(b"\r\n");
            }
            _ => given.extend_from_slice(line),
        }
    }
    given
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
        "scan: {wrong}\nscan FILE WAY [BYTES_A_READ], where WAY is byte-by-byte, together, two-passes, vte, vte-ansi or nothing"
    );
    ExitCode::FAILURE
}
