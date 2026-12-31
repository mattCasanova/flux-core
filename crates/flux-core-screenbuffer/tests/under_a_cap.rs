#![cfg(test)]

// The rows that wait above the screen, and the cap their caller
// keeps. The buffer drops no row itself: it says how many bytes may
// be read under a cap, how many rows a stop may send up, and by how
// much a cap was passed. A caller that reads by those never passes
// it, at any moment of a read; one that does not is told.

use flux_core_parser::Pushes;
use flux_core_screenbuffer_judge::Core;

struct Seeded(u64);

impl Seeded {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13_u32;
        self.0 ^= self.0 >> 7_u32;
        self.0 ^= self.0 << 17_u32;
        usize::try_from(self.0 % u64::try_from(below).expect("fits")).expect("fits")
    }
}

// What sends rows up: line feeds, lines that wrap, and each of the
// stops that send more rows than they have bytes.
const PIECES: &[&str] = &[
    "\n",
    "\n\n\n\n\n\n\n\n",
    "a line of text\r\n",
    "a line long enough to wrap on any screen these tests use, twice over at the least\r\n",
    "\x1b[999S",
    "\x1b[3S",
    "\x1b[1;1H\x1b[999M",
    "\x1b[2J",
    "x\x1b[2J",
    "x\x1b[300b",
    "\u{4e2d}\x1b[300b",
    "\x1b[?1049h\n\n\n\x1b[2J\x1b[999S\x1b[?1049l",
    "\x1bD\x1bD\x1bE",
    "\x1b[999B\n",
];

fn written(seed: u64, pieces: usize) -> Vec<u8> {
    let mut seeded = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut bytes = Vec::new();
    for _ in 0..pieces {
        bytes.extend_from_slice(PIECES[seeded.next(PIECES.len())].as_bytes());
    }
    bytes
}

#[test]
fn line_feeds_read_by_the_rule_never_pass_the_cap() {
    let bytes = vec![b'\n'; 65_536];
    for (columns, rows) in [(133, 41), (1_000, 41), (2, 3)] {
        let cap = columns * 100;
        let mut core = Core::new(columns, rows);
        assert_eq!(core.read_under(cap, &bytes), 0, "{columns} columns");
        assert!(core.buffer().cells_waiting() <= cap);
        assert_eq!(core.buffer().rows().waiting(), 100, "the cap is filled");
    }
}

#[test]
fn nothing_a_program_writes_passes_the_cap_read_by_the_rule() {
    for seed in 0..3_000_u64 {
        let sizes = [(133, 41), (7, 4), (2, 3), (1_000, 5), (10, 1)];
        let (columns, rows) = sizes[usize::try_from(seed).expect("small") % sizes.len()];
        // Room for the most one stop here can send up (a character
        // again 300 times: 301 rows of two columns), and for a
        // screen or two more. A cap with less room than one stop
        // asks for is passed by that stop, whatever its caller does.
        let cap = columns * (320 + rows * usize::try_from(seed % 3).expect("small"));
        let bytes = written(seed, 60);
        let mut core = Core::new(columns, rows);
        let passed = core.read_under(cap, &bytes);
        assert_eq!(
            passed, 0,
            "seed {seed}, {columns} by {rows}, a cap of {cap}"
        );
        assert_eq!(core.buffer().faults(), 0);
        // And the screen itself is what it is with no cap kept.
        let mut free = Core::new(columns, rows);
        free.read(&bytes);
        assert_eq!(core.held().front, free.held().front, "seed {seed}");
    }
}

#[test]
fn a_caller_that_reads_past_the_cap_is_told_and_no_row_is_dropped() {
    let (columns, rows, sent) = (20, 5, 5_000);
    let cap = columns * 100;
    let mut core = Core::new(columns, rows);
    core.read(&vec![b'\n'; sent]);
    let waiting = sent - (rows - 1);
    assert_eq!(core.buffer().rows().waiting(), waiting, "every row is kept");
    assert_eq!(core.buffer().passed(cap), (waiting - 100) * columns);
    assert_eq!(core.buffer().budget(cap), 0);
    // The caller lets rows go, down to its cap, and the pass is
    // behind it: nothing is told of it again.
    assert_eq!(core.read_under(cap, b"x"), 0);
    assert!(core.buffer().cells_waiting() <= cap);
    assert_eq!(core.buffer().passed(cap), 0);
}

// Rows come and are let go within one read: the pass is told by the
// most that waited, not by what waits at the end.
#[test]
fn a_cap_passed_in_the_middle_of_a_read_is_still_told() {
    let (columns, rows) = (20, 5);
    let cap = columns * 10;
    let mut core = Core::new(columns, rows);
    // Fifty rows go up, and then the program has them all let go.
    let mut bytes = vec![b'\n'; 54];
    bytes.extend_from_slice(b"\x1b[3J");
    core.read(&bytes);
    assert_eq!(core.buffer().rows().waiting(), 0);
    assert_eq!(core.buffer().budget(cap), 10);
    assert_eq!(core.buffer().passed(cap), (50 - 10) * columns);
}

#[test]
fn the_other_screen_sends_nothing_up() {
    let mut core = Core::new(20, 5);
    core.read(b"\x1b[?1049h");
    let buffer = core.buffer();
    assert_eq!(buffer.may_push(Pushes::Screen), 0);
    assert_eq!(buffer.may_push(Pushes::Rows(9)), 0);
    core.read(b"\x1b[?1049l");
    let first = core.buffer();
    assert_eq!(first.may_push(Pushes::Screen), 5);
    assert_eq!(first.may_push(Pushes::Rows(9)), 5);
    assert_eq!(first.may_push(Pushes::Rows(2)), 2);
    // A wide character takes two cells: ten to a row of twenty.
    assert_eq!(first.may_push(Pushes::Characters(100)), 11);
}

// A stop can ask for more rows than a small cap has room for at all.
// `may_push` says so before it is applied; applied, the cap is
// passed and the pass is told.
#[test]
fn a_stop_that_asks_for_more_than_the_cap_holds_is_told() {
    let (columns, rows) = (20, 5);
    let cap = columns * 10;
    let mut core = Core::new(columns, rows);
    let passed = core.read_under(cap, b"x\x1b[2000b");
    assert_eq!(core.buffer().rows().waiting(), 2_001 / columns + 1 - rows);
    assert_eq!(passed, (2_001 / columns + 1 - rows - 10) * columns);
}

// The count a caller makes room by is held to what the stop then
// sends up: at the narrowest screens, at odd widths, for a wide
// character and a narrow one, from every column a cursor can stand
// on and with a wrap owed.
#[test]
fn a_character_written_again_sends_up_no_more_rows_than_it_is_said_to() {
    let mut seeded = Seeded(0x2545_F491_4F6C_DD1D);
    let mut most_sent = 0_usize;
    for _ in 0_u16..4_000 {
        let columns = [2_usize, 3, 4, 5, 7, 20][seeded.next(6)];
        let rows = [1_usize, 2, 5][seeded.next(3)];
        let character = ["x", "\u{4e2d}"][seeded.next(2)];
        let before = "y".repeat(seeded.next(columns * 2));
        let times = u16::try_from(seeded.next(90) + 1).expect("fits");
        let mut core = Core::new(columns, rows);
        core.read(format!("{before}{character}").as_bytes());
        let said = core.buffer().may_push(Pushes::Characters(times));
        let waited = core.buffer().rows().waiting();
        core.read(format!("\x1b[{times}b").as_bytes());
        let sent = core.buffer().rows().waiting() - waited;
        assert!(
            sent <= said,
            "{columns} by {rows}, {character:?} after {} cells, {times} times: {sent} rows sent, {said} said",
            before.len()
        );
        most_sent = most_sent.max(sent);
    }
    assert!(
        most_sent >= 90,
        "the test sent up {most_sent} rows at the most"
    );
}
