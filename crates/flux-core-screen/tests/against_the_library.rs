#![cfg(test)]

// The core's screen against the library's, fed the same bytes: all
// that a screen holds must be the same, but for the listed
// differences. Each step of the screen's plan adds what it builds to
// what is written here.

use flux_core_judge::{Cut, pieces};
use flux_core_screen_judge::{Core, Held, Library};

struct Seeded(u64);

impl Seeded {
    fn next(&mut self, under: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33_u32) % u64::try_from(under).expect("a small bound"))
            .expect("under a small bound")
    }

    fn one_of<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.next(of.len())]
    }
}

const WORDS: &[&str] = &[
    "a",
    "hello",
    "the quick brown fox",
    " ",
    "  ",
    "x",
    "lqkmjx",
    "~`_",
    "0123456789",
];
// Wide, of no width, the soft hyphen, and ones past the first plane.
const ODD: &[&str] = &[
    "中",
    "日本語",
    "e\u{301}",
    "\u{ad}",
    "é",
    "😀",
    "a\u{200d}b",
    "ｗｉｄｅ",
    "\u{300}",
    "한",
];
const CONTROLS: &[&str] = &[
    "\n", "\n", "\r", "\r\n", "\r\n", "\x08", "\t", "\t\t", "\x0b", "\x0c", "\x1bM", "\x1bD",
    "\x1bE", "\x0e", "\x0f", "\x07",
];
const SETS: &[&str] = &[
    "\x1b(0", "\x1b(B", "\x1b)0", "\x1b)B", "\x1b*0", "\x1b+0", "\x1bn", "\x1bo",
];
const LOOKS: &[&str] = &[
    "\x1b[m",
    "\x1b[0m",
    "\x1b[1m",
    "\x1b[2m",
    "\x1b[3m",
    "\x1b[4m",
    "\x1b[4:3m",
    "\x1b[21m",
    "\x1b[7m",
    "\x1b[8m",
    "\x1b[9m",
    "\x1b[22m",
    "\x1b[23m",
    "\x1b[24m",
    "\x1b[27m",
    "\x1b[28m",
    "\x1b[29m",
    "\x1b[31m",
    "\x1b[42m",
    "\x1b[93m",
    "\x1b[104m",
    "\x1b[39m",
    "\x1b[49m",
    "\x1b[38;5;200m",
    "\x1b[48;5;17m",
    "\x1b[38;2;1;2;3m",
    "\x1b[48;2;250;0;9m",
    "\x1b[58;5;9m",
    "\x1b[58;2;4;5;6m",
    "\x1b[59m",
    "\x1b[1;4;31;44m",
    "\x1b[5m",
    "\x1b[25m",
];

// What step 3 of the plan builds: text, the plain controls, the sets
// of characters and the pen.
fn written(seed: u64, pieces: usize) -> Vec<u8> {
    let mut seeded = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut bytes = Vec::new();
    for _ in 0..pieces {
        let piece = match seeded.next(10) {
            0..=3 => seeded.one_of(WORDS),
            4 => seeded.one_of(ODD),
            5..=7 => seeded.one_of(CONTROLS),
            8 => seeded.one_of(SETS),
            _ => seeded.one_of(LOOKS),
        };
        bytes.extend_from_slice(piece.as_bytes());
    }
    bytes
}

fn both(columns: usize, rows: usize, bytes: &[u8], cut: Cut) -> (Held, Held) {
    let mut library = Library::new(columns, rows);
    let mut core = Core::new(columns, rows);
    for piece in pieces(bytes, cut) {
        library.read(piece);
        core.read(piece);
    }
    assert_eq!(
        core.screen().faults(),
        0,
        "the core's screen lost its place"
    );
    (core.held(), library.held().less_what_the_core_leaves_out())
}

fn shown(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).escape_debug().to_string()
}

#[test]
fn text_and_controls_leave_the_screen_the_library_s_leaves() {
    let sizes = [(7, 4), (2, 3), (20, 6), (80, 24), (3, 1), (10, 2), (5, 5)];
    for seed in 0..3_000_u64 {
        let (columns, rows) = sizes[usize::try_from(seed).expect("small") % sizes.len()];
        let bytes = written(seed, 40);
        let (core, library) = both(columns, rows, &bytes, Cut::Whole);
        assert!(
            core == library,
            "seed {seed}, {columns} by {rows}: {}\n{:#?}",
            shown(&bytes),
            core.differences(&library)
        );
    }
}

#[test]
fn and_the_same_at_every_cut() {
    for seed in 0..300_u64 {
        let bytes = written(seed, 30);
        for cut in [Cut::Each(1), Cut::Each(5), Cut::At(bytes.len() / 3)] {
            let (core, library) = both(9, 4, &bytes, cut);
            assert!(
                core == library,
                "seed {seed}, {cut:?}: {}\n{:#?}",
                shown(&bytes),
                core.differences(&library)
            );
        }
    }
}

// More rows sent up than one test of forty pieces sends.
#[test]
fn many_rows_go_up_as_the_library_s_do() {
    let mut bytes = Vec::new();
    for line in 0..2_000_u32 {
        bytes.extend_from_slice(format!("\x1b[3{}mline {line} of text\r\n", line % 8).as_bytes());
    }
    let (core, library) = both(12, 5, &bytes, Cut::Whole);
    assert_eq!(core.above.len(), library.above.len());
    assert!(core == library, "{:#?}", core.differences(&library));
}

// The straight way of writing a run against the plain way, which is
// its judge: a screen with the straight way shut must hold the same.
#[test]
fn a_run_written_straight_leaves_what_the_plain_way_leaves() {
    let sizes = [(7, 4), (2, 3), (20, 6), (80, 24), (3, 1), (10, 2), (5, 5)];
    let mut straight = 0;
    for seed in 0..3_000_u64 {
        let (columns, rows) = sizes[usize::try_from(seed).expect("small") % sizes.len()];
        let bytes = written(seed.wrapping_add(50_000), 40);
        let mut quick = Core::new(columns, rows);
        let mut plain = Core::plain_only(columns, rows);
        quick.read(&bytes);
        plain.read(&bytes);
        assert_eq!(
            plain.screen().runs_written_straight(),
            0,
            "the switch is shut"
        );
        straight += quick.screen().runs_written_straight();
        let (quick, plain) = (quick.held(), plain.held());
        assert!(
            quick == plain,
            "seed {seed}, {columns} by {rows}: {}\n{:#?}",
            shown(&bytes),
            quick.differences(&plain)
        );
    }
    assert!(
        straight > 10_000,
        "only {straight} runs were written straight"
    );
}
