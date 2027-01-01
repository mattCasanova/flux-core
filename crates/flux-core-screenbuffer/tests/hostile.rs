#![cfg(test)]

// Bytes meant to break the screen buffer: made at random and leaning
// on what moves rows and cells, with counts far past any screen.
// Nothing is asked but that it reads them to the end, holds what the
// library holds, and keeps no more than its caller lets it.

use flux_core_parser::Parser;
use flux_core_screenbuffer::ScreenBuffer;
use flux_core_screenbuffer_judge::{Core, Library};

const BLOCK: usize = 64 * 1024;
// Sixteen megabytes where the build is one made to run fast, as
// `cargo test --release` is; an eighth of that where it is not,
// which is what the checks run.
const BLOCKS: u64 = if cfg!(debug_assertions) { 32 } else { 256 };
// More rows than two blocks of the store's hold at this width.
const ROOM_TO_SPARE: usize = 16 * 1024;
const SIZES: [(usize, usize); 6] = [(2, 1), (3, 2), (7, 4), (20, 6), (80, 24), (133, 41)];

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

    // Mostly small, sometimes of a screen's size, sometimes far past
    // anything a screen has.
    fn count(&mut self) -> String {
        match self.next(20) {
            0 => String::new(),
            1..=11 => self.next(12).to_string(),
            12..=16 => self.next(300).to_string(),
            17 => "65535".to_owned(),
            18 => "4294967295".to_owned(),
            _ => "99999999999999999999".to_owned(),
        }
    }
}

const TEXT: &[&str] = &[
    "a",
    "hello there",
    "0123456789012345678901234567890123456789",
    " ",
    "\u{4e2d}",
    "\u{65e5}\u{672c}\u{8a9e}",
    "e\u{301}",
    "\u{301}",
    "\u{1f600}",
    "\t",
    "\r",
    "\n",
    "\r\n",
    "\x08",
];
// What moves rows, cells and the cursor, each taking a count.
const COUNTED: &[&str] = &[
    "A", "B", "C", "D", "E", "F", "G", "d", "e", "a", "`", "S", "T", "L", "M", "@", "P", "X", "b",
    "J", "K", "I", "Z", "g", "n",
];
const PLAIN: &[&str] = &[
    "\x1bM",
    "\x1bD",
    "\x1bE",
    "\x1bH",
    "\x1b7",
    "\x1b8",
    "\x1b#8",
    "\x1bc",
    "\x1b(0",
    "\x1b(B",
    "\x0e",
    "\x0f",
    "\x1b[m",
    "\x1b[7m",
    "\x1b[4:3m",
    "\x1b[41m",
    "\x1b[48;2;1;2;3m",
    "\x1b[38;5;200m",
    "\x1b[22;0t",
    "\x1b[23;0t",
    "\x1b]0;a title\x07",
    "\x1b]2;\x07",
    "\x1b[c",
    "\x1b[6n",
    "\x1b[18t",
];
const MODES: &[&str] = &[
    "4", "20", "?1", "?3", "?6", "?7", "?25", "?47", "?1047", "?1049", "?2004", "?2026",
];

// A block that leans on what moves rows and cells, so that most of
// it does: text, a sequence with a count, a region, a mode, and now
// and then a byte of any kind.
fn hostile(seed: u64, length: usize) -> Vec<u8> {
    let mut seeded = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut bytes = Vec::with_capacity(length + 64);
    while bytes.len() < length {
        match seeded.next(16) {
            0..=4 => bytes.extend(seeded.one_of(TEXT).bytes()),
            5..=9 => {
                let count = seeded.count();
                bytes.extend(format!("\x1b[{count}{}", seeded.one_of(COUNTED)).bytes());
            }
            10 => {
                let (top, bottom) = (seeded.count(), seeded.count());
                let last = seeded.one_of(&["r", "H", "f"]);
                bytes.extend(format!("\x1b[{top};{bottom}{last}").bytes());
            }
            11 => {
                let set = seeded.one_of(&["h", "l"]);
                bytes.extend(format!("\x1b[{}{set}", seeded.one_of(MODES)).bytes());
            }
            12..=14 => bytes.extend(seeded.one_of(PLAIN).bytes()),
            _ => bytes.push(u8::try_from(seeded.next(256)).expect("a byte")),
        }
    }
    bytes
}

// A screen that returns at the first byte must fail this: each block
// is read by both, and all that either holds is compared.
#[test]
fn bytes_meant_to_break_it_leave_what_the_library_s_screen_holds() {
    let mut moved = 0_usize;
    for seed in 0..BLOCKS {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let bytes = hostile(seed, BLOCK);
        let mut core = Core::new(columns, rows);
        let mut library = Library::new(columns, rows);
        // In reads of a size a pty gives, so that the rows above are
        // let go as a caller lets them.
        for read in bytes.chunks(4096) {
            core.read(read);
            library.read(read);
        }
        assert_eq!(
            core.buffer().faults(),
            0,
            "seed {seed}: the screen lost its place"
        );
        moved += core.buffer().rows().waiting();
        let differences = core
            .held()
            .differences(&library.held().less_what_the_core_leaves_out());
        assert!(
            differences.is_empty(),
            "seed {seed}, {columns} by {rows}: {:#?}",
            differences.iter().take(3).collect::<Vec<_>>()
        );
    }
    assert!(
        moved > 10_000,
        "only {moved} rows were left above the screens"
    );
}

// Read under a cap, as a caller reads: however much is written, the
// rows that wait stay under it and the room made for rows stops
// growing.
#[test]
fn under_a_cap_it_holds_no_more_however_much_is_written() {
    let (columns, rows) = (20, 6);
    let kept = 2_000;
    let cap = kept * columns;
    let mut core = Core::new(columns, rows);
    let mut most = 0;
    for seed in 0..BLOCKS {
        // Counts past the cap in one sequence are a pass the caller
        // is told of before it happens (`under_a_cap.rs`): here the
        // text alone is written, with line ends.
        let text: Vec<u8> = hostile(seed, BLOCK)
            .into_iter()
            .filter(|byte| matches!(byte, b' '..=b'~' | b'\n' | b'\r'))
            .collect();
        assert_eq!(
            core.read_under(cap, &text),
            0,
            "seed {seed}: the cap was passed"
        );
        assert!(core.buffer().rows().waiting() <= kept, "seed {seed}");
        if seed == 8 {
            most = core.buffer().rows_made();
        }
        if seed > 8 {
            assert_eq!(
                core.buffer().rows_made(),
                most,
                "seed {seed}: more room was made"
            );
        }
    }
    assert!(most >= kept, "{most}");
}

// What the buffer keeps beside rows has a most, and each is fed past.
#[test]
fn each_thing_it_keeps_is_fed_past_its_most() {
    let mut core = Core::new(20, 6);
    let long = "t".repeat(5_000);
    for _ in 0_u16..5_000 {
        core.read(format!("\x1b]2;{long}\x07\x1b[22;0t").as_bytes());
    }
    let buffer = core.buffer();
    assert_eq!(buffer.title().map(str::len), Some(2_048));
    assert_eq!(buffer.title_stack().len(), 4_096);
    assert!(
        buffer
            .title_stack()
            .iter()
            .flatten()
            .all(|title| title.len() == 2_048)
    );
    // A color past the last there is, a tab stop in every column and
    // past the last, a region and a place far past the screen.
    for index in 0_u16..1_000 {
        core.read(format!("\x1b]4;{index};rgb:12/34/56\x07").as_bytes());
    }
    for _ in 0_u16..1_000 {
        core.read(b"\x1bH\x1b[C");
    }
    core.read(b"\x1b[99999;99999r\x1b[99999;99999H\x1b[99999C\x1b[99999B");
    let after = core.buffer();
    assert_eq!(
        (0..2_000)
            .filter(|index| after.color(*index).is_some())
            .count(),
        256
    );
    assert_eq!(after.tab_stops().len(), 20);
    assert_eq!(after.faults(), 0);
    assert_eq!(after.rows_made(), Core::new(20, 6).buffer().rows_made());
}

// Every row that leaves by any way is used again: whatever is
// written, the room made for rows is no more than the most rows
// there ever were at once, and a little to spare.
#[test]
fn a_row_that_leaves_is_used_again_whatever_is_written() {
    let kept = 2_000;
    let mut buffer = ScreenBuffer::new(20, 6);
    let mut parser = Parser::new();
    let mut most_at_once = 0;
    for seed in 0..BLOCKS {
        for read in hostile(seed, BLOCK).chunks(4096) {
            parser.all(read, &mut buffer);
            let first = buffer
                .behind()
                .map_or_else(|| buffer.rows(), |behind| behind.rows());
            most_at_once = most_at_once.max(first.most_waiting());
            let over = first.waiting().saturating_sub(kept);
            buffer.let_go(over);
        }
        assert!(
            buffer.rows_made() <= most_at_once + ROOM_TO_SPARE,
            "seed {seed}: room for {} rows, where {most_at_once} were the most at once",
            buffer.rows_made()
        );
    }
    assert_eq!(buffer.faults(), 0);
}

fn every_cell(buffer: &ScreenBuffer) -> Vec<Vec<flux_core_screenbuffer::Cell>> {
    let first = buffer
        .behind()
        .map_or_else(|| buffer.rows(), |behind| behind.rows());
    let waiting = (0..first.waiting()).map(|nth| first.waiting_cells(nth));
    let on_screens = [first, buffer.rows()];
    let shown = on_screens
        .iter()
        .flat_map(|rows| (0..rows.on_screen()).map(|row| rows.cells(row)));
    waiting
        .chain(shown)
        .map(|cells| cells.expect("a row there is").to_vec())
        .collect()
}

// Room given back changes nothing that is held: a buffer that gives
// its spare room back, over and over, holds cell for cell what one
// that never does holds, fed the same bytes and let go of the same
// rows. Rows written into room made again hold nothing of the rows
// that were there before.
#[test]
fn room_given_back_changes_no_cell_whatever_is_written_after() {
    for (columns, rows) in [(20, 6), (133, 41)] {
        let mut gives = ScreenBuffer::new(columns, rows);
        let mut keeps = ScreenBuffer::new(columns, rows);
        let mut parsers = (Parser::new(), Parser::new());
        let mut went = 0;
        for seed in 0..8 {
            for (nth, read) in hostile(seed, BLOCK).chunks(4096).enumerate() {
                parsers.0.all(read, &mut gives);
                parsers.1.all(read, &mut keeps);
                // Most often the oldest rows past a cap, sometimes
                // every row, and now and then none.
                let most = match nth % 5 {
                    0 => usize::MAX,
                    1 => 0,
                    _ => gives.rows().waiting().saturating_sub(300),
                };
                assert_eq!(gives.let_go(most), keeps.let_go(most));
                if nth % 3 != 2 {
                    went += gives.release_spare();
                }
                assert_eq!(gives.cursor(), keeps.cursor(), "seed {seed}, read {nth}");
                assert_eq!(
                    every_cell(&gives),
                    every_cell(&keeps),
                    "seed {seed}, read {nth}, {columns} columns"
                );
            }
        }
        assert!(went > 0, "{columns} columns: no room ever went back");
        assert_eq!(gives.faults(), 0);
        assert!(gives.rows_made() <= keeps.rows_made());
    }
}

// What goes back is every block of rows with none in use but one,
// and `rows_made` says so. Rows that are held pin their blocks: with
// all of them let go the buffer holds a screen's rows and a block
// to spare, and asked again it gives nothing more.
#[test]
fn room_goes_back_when_asked_and_not_before() {
    let mut buffer = ScreenBuffer::new(118, 41);
    let mut parser = Parser::new();
    let small = buffer.rows_made();
    parser.all("a line\r\n".repeat(20_000).as_bytes(), &mut buffer);
    let large = buffer.rows_made();
    assert!(large >= 20_000, "{large}");
    assert_eq!(buffer.release_spare(), 0, "every row is held");
    assert_eq!(buffer.let_go(usize::MAX), 20_000 - 40);
    assert_eq!(
        buffer.rows_made(),
        large,
        "to let rows go gives no room back"
    );
    let went = buffer.release_spare();
    assert_eq!(buffer.rows_made(), large - went);
    assert!(
        buffer.rows_made() <= 3 * small,
        "room for {} rows is kept, where a new buffer has {small}",
        buffer.rows_made()
    );
    assert_eq!(buffer.release_spare(), 0, "nothing more is spare");
    parser.all("more\r\n".repeat(20_000).as_bytes(), &mut buffer);
    assert_eq!(buffer.rows_made(), large, "the same room is made again");
    assert_eq!(buffer.faults(), 0);
}

// A block with one row in use is not spare. The screen's two rows
// are put on either side of where one block ends and the next
// starts, each the one row of its block that is held, and both are
// there after.
#[test]
fn a_block_with_one_row_held_is_kept() {
    for lines in 2_040_usize..2_060 {
        let mut gives = ScreenBuffer::new(20, 2);
        let mut keeps = ScreenBuffer::new(20, 2);
        let text = "\r\na line".repeat(lines);
        Parser::new().all(text.as_bytes(), &mut gives);
        Parser::new().all(text.as_bytes(), &mut keeps);
        assert_eq!(gives.let_go(usize::MAX), keeps.let_go(usize::MAX));
        gives.release_spare();
        assert_eq!(every_cell(&gives), every_cell(&keeps), "{lines} lines");
        assert_eq!(gives.faults(), 0);
    }
}
