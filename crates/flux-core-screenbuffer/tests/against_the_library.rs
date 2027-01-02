#![cfg(test)]

// The core's screen against the library's, fed the same bytes: all
// that a screen holds must be the same, but for the listed
// differences. Each step of the screen's plan adds what it builds to
// what is written here.

use std::fmt::Write as _;

use flux_core_judge::{Cut, pieces};
use flux_core_parser::Parser;
use flux_core_screenbuffer::{Cell, Changed, Line, ScreenBuffer};
use flux_core_screenbuffer_judge::{Core, Held, Library, SeenLine, SeenRow, lines_of};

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

// The last bytes of the sequences step 4 builds: moves, erases,
// inserts, deletes, scrolls, tabs and the region.
const MOVES: &[&str] = &[
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "Z", "`", "a", "d", "e", "f",
];
const CHANGES: &[&str] = &["@", "P", "X", "L", "M", "S", "T", "J", "K", "g", "r"];
const SHORT: &[&str] = &[
    "\x1b7", "\x1b8", "\x1b[s", "\x1b[u", "\x1bH", "\x1b#8", "\x1b[r", "\x1b[3J",
];

// What step 5 builds: the modes, set, reset and asked after; the
// other screen; a reset; the questions a program is answered; the
// cursor's style; titles; colors.
const PRIVATE: &[&str] = &[
    "1", "3", "6", "7", "12", "25", "47", "1000", "1002", "1003", "1004", "1005", "1006", "1007",
    "1042", "1049", "1049", "1049", "2004", "2026", "9999",
];
const PUBLIC: &[&str] = &["4", "4", "20", "2", "999"];
const ASKED: &[&str] = &[
    "\x1b[c",
    "\x1b[>c",
    "\x1b[=c",
    "\x1b[5n",
    "\x1b[6n",
    "\x1b[7n",
    "\x1b[18t",
    "\x1b[14t",
    "\x1b]10;?\x07",
    "\x1b]11;?\x1b\\",
    "\x1b]4;5;?\x07",
    "\x1b]12;?\x07",
];
const KEPT: &[&str] = &[
    "\x1bc",
    "\x1b=",
    "\x1b>",
    "\x1b[ q",
    "\x1b[0 q",
    "\x1b[1 q",
    "\x1b[2 q",
    "\x1b[3 q",
    "\x1b[4 q",
    "\x1b[5 q",
    "\x1b[6 q",
    "\x1b]2;a title\x07",
    "\x1b]0;another\x1b\\",
    "\x1b]2;\x07",
    "\x1b[22;0t",
    "\x1b[22;0t",
    "\x1b[23;0t",
    "\x1b[23;0t",
    "\x1b[23;0t",
    "\x1b]4;1;rgb:ff/00/00\x07",
    "\x1b]4;255;#102030\x07",
    "\x1b]104;1\x07",
    "\x1b]104\x07",
    "\x1b]10;#123456\x07",
    "\x1b]11;rgb:1/2/3\x07",
    "\x1b]12;#abcdef\x07",
    "\x1b]110\x07",
    "\x1b]111\x07",
    "\x1b]112\x07",
    "\x1b[3b",
    "\x1b[999b",
    "\x07",
    "\x1a",
    "\x1b]8;;http://example.com\x07",
    "\x1b]8;;\x07",
    "\x1b]50;CursorShape=1\x07",
    "\x1b]50;CursorShape=2\x07",
];

fn a_mode(seeded: &mut Seeded) -> String {
    let (private, public) = (seeded.one_of(PRIVATE), seeded.one_of(PUBLIC));
    let last = seeded.one_of(&["h", "l", "h", "l", "$p"]);
    if seeded.next(4) == 0 {
        format!("\x1b[{public}{last}")
    } else {
        format!("\x1b[?{private}{last}")
    }
}

fn number(seeded: &mut Seeded) -> String {
    match seeded.next(12) {
        0 => String::new(),
        1 => "0".to_owned(),
        2 => "999".to_owned(),
        _ => seeded.next(9).to_string(),
    }
}

fn sequence(seeded: &mut Seeded, last: &[&str]) -> String {
    let (first, second) = (number(seeded), number(seeded));
    let last = seeded.one_of(last);
    if seeded.next(3) == 0 {
        format!("\x1b[{first};{second}{last}")
    } else {
        format!("\x1b[{first}{last}")
    }
}

// What the plan's steps have built so far: text, the plain controls,
// the sets of characters and the pen (step 3); moves, erases,
// inserts, deletes, scrolls, tabs, the region, the saved cursor
// (step 4).
fn written(seed: u64, pieces: usize) -> Vec<String> {
    let mut seeded = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut made = Vec::new();
    for _ in 0..pieces {
        let piece = match seeded.next(22) {
            0..=4 => seeded.one_of(WORDS).to_owned(),
            5 => seeded.one_of(ODD).to_owned(),
            6..=7 => seeded.one_of(CONTROLS).to_owned(),
            8 => seeded.one_of(SETS).to_owned(),
            9 => seeded.one_of(LOOKS).to_owned(),
            10..=12 => sequence(&mut seeded, MOVES),
            13..=14 => sequence(&mut seeded, CHANGES),
            15 => seeded.one_of(SHORT).to_owned(),
            16..=18 => a_mode(&mut seeded),
            19 => seeded.one_of(ASKED).to_owned(),
            _ => seeded.one_of(KEPT).to_owned(),
        };
        made.push(piece);
    }
    made
}

fn joined(pieces: &[String]) -> Vec<u8> {
    pieces.concat().into_bytes()
}

// The fewest of a stream's pieces that still fail, found by leaving
// each out in turn: what is left is short enough to read.
fn fewest(mut pieces: Vec<String>, fails: impl Fn(&[u8]) -> bool) -> String {
    let mut at = 0;
    while at < pieces.len() {
        let mut without = pieces.clone();
        without.remove(at);
        if fails(&joined(&without)) {
            pieces = without;
        } else {
            at += 1;
        }
    }
    shown(&joined(&pieces))
}

fn both(columns: usize, rows: usize, bytes: &[u8], cut: Cut) -> (Held, Held) {
    let mut library = Library::new(columns, rows);
    let mut core = Core::new(columns, rows);
    for piece in pieces(bytes, cut) {
        library.read(piece);
        core.read(piece);
    }
    assert_eq!(
        core.buffer().faults(),
        0,
        "the core's screen lost its place"
    );
    (core.held(), library.held().less_what_the_core_leaves_out())
}

fn shown(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).escape_debug().to_string()
}

fn differ(columns: usize, rows: usize, bytes: &[u8], cut: Cut) -> Vec<String> {
    let (core, library) = both(columns, rows, bytes, cut);
    core.differences(&library)
}

// How many made streams each test feeds: more where `SEEDS` says so,
// for a long run by hand.
fn seeds() -> u64 {
    std::env::var("SEEDS")
        .ok()
        .and_then(|asked| asked.parse().ok())
        .unwrap_or(20_000)
}

const SIZES: [(usize, usize); 7] = [(7, 4), (2, 3), (20, 6), (80, 24), (3, 1), (10, 2), (5, 5)];

#[test]
fn what_is_written_leaves_the_screen_the_library_s_leaves() {
    for seed in 0..seeds() {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let pieces = written(seed, 40);
        if differ(columns, rows, &joined(&pieces), Cut::Whole).is_empty() {
            continue;
        }
        let least = fewest(pieces, |bytes| {
            !differ(columns, rows, bytes, Cut::Whole).is_empty()
        });
        panic!("seed {seed}, {columns} by {rows}: {least}");
    }
}

#[test]
fn and_the_same_at_every_cut() {
    for seed in 0..300_u64 {
        let bytes = joined(&written(seed, 30));
        for cut in [Cut::Each(1), Cut::Each(5), Cut::At(bytes.len() / 3)] {
            let found = differ(9, 4, &bytes, cut);
            assert!(
                found.is_empty(),
                "seed {seed}, {cut:?}: {}\n{found:#?}",
                shown(&bytes)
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

fn quick_and_plain_differ(columns: usize, rows: usize, bytes: &[u8]) -> (Vec<String>, u64) {
    let mut quick = Core::new(columns, rows);
    let mut plain = Core::plain_only(columns, rows);
    quick.read(bytes);
    plain.read(bytes);
    assert_eq!(
        plain.buffer().runs_written_straight(),
        0,
        "the switch is shut"
    );
    let straight = quick.buffer().runs_written_straight();
    (quick.held().differences(&plain.held()), straight)
}

// The straight way of writing a run against the plain way, which is
// its judge: a screen with the straight way shut must hold the same.
#[test]
fn a_run_written_straight_leaves_what_the_plain_way_leaves() {
    let mut straight = 0;
    for seed in 0..seeds() {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let pieces = written(seed.wrapping_add(50_000), 40);
        let (found, runs) = quick_and_plain_differ(columns, rows, &joined(&pieces));
        straight += runs;
        if found.is_empty() {
            continue;
        }
        let least = fewest(pieces, |bytes| {
            !quick_and_plain_differ(columns, rows, bytes).0.is_empty()
        });
        panic!("seed {seed}, {columns} by {rows}: {least}");
    }
    assert!(
        straight > 10_000,
        "only {straight} runs were written straight"
    );
}

// What the made streams reach too seldom to be trusted with: each a
// few bytes that show one thing.
#[test]
fn a_few_things_the_made_streams_seldom_reach() {
    let shown_by: [(&str, &[u8]); 9] = [
        (
            "a mark of no width alone makes its row one in use",
            b"\x1b[2;1H \xcc\x81\x1b[1;1H\x1b[2Jx",
        ),
        (
            "a mark of no width joins the first half of a wide character",
            b"\x1b[3;1H\xe4\xb8\xad\xcc\x81\x1b[3;1H \x1b[1;1H\x1b[2Jx",
        ),
        (
            "a reset makes the other screen's saved cursor new too",
            b"\x1b[?1049h\x1b[3;3H\x1b[31m\x1b7\x1bc\x1b[?1049hx\x1b8y",
        ),
        (
            "a wrap's mark left mid-row by a tab stop is carried by a shift",
            b"\x1b[1;99Ha\x1b[Zb\x1b[1;1H\x1b[6@",
        ),
        (
            "the same, on the wider screen",
            b"\x1b[1;99Ha\x1b[Zb\x1b[1;1H\x1b[9@",
        ),
        (
            "the first screen is as it was left",
            b"one\r\ntwo\x1b[41m\x1b7\x1b[?1049h\x1b[2;2Hother\x1b[?1049l!\x1b8?",
        ),
        (
            "a wide character inserted takes two cells' room",
            b"abcdef\x1b[1;2H\x1b[4h\xe4\xb8\xad\xe4\xb8\xad\xe4\xb8\xadz",
        ),
        (
            "more titles put by than a screen keeps",
            b"\x1b]2;kept\x07\x1b[22;0t\x1b]2;\x07\x1b[22;0t\x1b[23;0t\x1b[23;0t\x1b[23;0t",
        ),
        (
            "the other screen keeps no row that leaves its top",
            b"a\r\nb\r\n\x1b[?1049h1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n\x1b[3J\x1b[?1049l",
        ),
    ];
    for (what, bytes) in shown_by {
        for (columns, rows) in [(7, 4), (10, 2)] {
            let found = differ(columns, rows, bytes, Cut::Whole);
            assert!(found.is_empty(), "{what}, {columns} by {rows}: {found:#?}");
        }
    }
}

// One title more than the library keeps: the oldest goes, and the
// rest come back in their order.
#[test]
fn the_oldest_title_goes_when_too_many_are_put_by() {
    let mut bytes = Vec::new();
    for title in 0..4_100_u32 {
        bytes.extend_from_slice(format!("\x1b]2;title {title}\x07\x1b[22;0t").as_bytes());
    }
    // A few are taken back, so that the judge has room to look: it
    // sees the library's titles by putting one more by.
    bytes.extend_from_slice(&b"\x1b[23;0t".repeat(10));
    let (core, library) = both(7, 4, &bytes, Cut::Whole);
    assert_eq!(core.title_stack.len(), 4_086);
    assert_eq!(
        core.title_stack.first(),
        Some(&Some("title 4".to_owned())),
        "the four oldest went"
    );
    assert!(core == library, "{:#?}", core.differences(&library));
}

fn on_screen(buffer: &ScreenBuffer) -> Vec<Vec<Cell>> {
    let rows = buffer.rows();
    (0..rows.on_screen())
        .map(|row| rows.cells(row).expect("a row of the screen").to_vec())
        .collect()
}

// Where the screen is not as it was and the changes taken do not say
// so: nothing, if the marks are right.
fn unmarked_change(before: &[Vec<Cell>], after: &[Vec<Cell>], changed: &Changed) -> Option<String> {
    let Changed::Rows(marked) = changed else {
        return None;
    };
    if before.len() != after.len() {
        return Some("the screen's height changed".to_owned());
    }
    for (row, (was, is)) in before.iter().zip(after).enumerate() {
        let columns = marked
            .iter()
            .find(|(marked, _)| *marked == row)
            .map_or(0..0, |(_, columns)| columns.clone());
        for (column, (old, new)) in was.iter().zip(is).enumerate() {
            if old != new && !columns.contains(&column) {
                return Some(format!("row {row} column {column}, marked {columns:?}"));
            }
        }
    }
    None
}

// The library's own marks of what changed Flux does not use, so this
// is held to nothing but itself: after any bytes, every cell outside
// what was marked is what it was. A wrap is a cell's, so it is held
// with the cells.
#[test]
fn every_cell_not_marked_changed_is_as_it_was() {
    let mut by_rows = 0_u64;
    for seed in 0..seeds() / 4 {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let mut buffer = ScreenBuffer::new(columns, rows);
        let mut parser = Parser::new();
        assert_eq!(buffer.take_changed(), Changed::All);
        for piece in written(seed, 40) {
            let before = on_screen(&buffer);
            parser.all(piece.as_bytes(), &mut buffer);
            let changed = buffer.take_changed();
            by_rows += u64::from(matches!(changed, Changed::Rows(_)));
            let found = unmarked_change(&before, &on_screen(&buffer), &changed);
            assert_eq!(
                found,
                None,
                "seed {seed}, after {}",
                shown(piece.as_bytes())
            );
        }
        assert_eq!(buffer.take_changed(), Changed::Rows(Vec::new()));
    }
    assert!(
        by_rows > seeds(),
        "only {by_rows} changes were told by their rows"
    );
}

// A screen that marks everything at every write would pass the test
// above: one cell written marks its row, its columns, and no other.
#[test]
fn a_write_marks_the_cells_it_wrote_and_no_others() {
    let mut buffer = ScreenBuffer::new(20, 5);
    let mut parser = Parser::new();
    assert_eq!(
        buffer.take_changed(),
        Changed::All,
        "a new screen is all new"
    );
    parser.all(b"\x1b[3;5Hx", &mut buffer);
    assert_eq!(buffer.take_changed(), Changed::Rows(vec![(2, 4..5)]));
    parser.all(b"\x1b[1;1Hab\x1b[4;10Hwxyz\x1b[4;2H!", &mut buffer);
    assert_eq!(
        buffer.take_changed(),
        Changed::Rows(vec![(0, 0..2), (3, 1..13)])
    );
    parser.all(b"\x1b[2;2H\x1b[31m", &mut buffer);
    assert_eq!(
        buffer.take_changed(),
        Changed::Rows(Vec::new()),
        "a move and a pen change nothing"
    );
    // An erase of what was never written stores nothing.
    parser.all(b"\x1b[2;1H\x1b[0m\x1b[K", &mut buffer);
    assert_eq!(buffer.take_changed(), Changed::Rows(Vec::new()));
    parser.all(b"\x1b[3;1H\x1b[K", &mut buffer);
    assert_eq!(buffer.take_changed(), Changed::Rows(vec![(2, 0..5)]));
    for moves_rows in [
        &b"\x1b[5;1H\n"[..],
        b"\x1b[1;1H\x1bM",
        b"\x1b[2L",
        b"\x1b[?1049h",
        b"\x1b[?1049l",
        b"\x1bc",
    ] {
        parser.all(moves_rows, &mut buffer);
        assert_eq!(buffer.take_changed(), Changed::All, "{}", shown(moves_rows));
    }
}

fn core_s_lines(core: &Core) -> Vec<SeenLine> {
    let rows = core.buffer().rows();
    let waiting = (0..rows.waiting()).filter_map(|nth| rows.waiting_cells(nth));
    let front = (0..rows.on_screen()).filter_map(|row| rows.cells(row));
    let mut lines: Vec<Line> = Vec::new();
    for row in waiting.chain(front) {
        if lines.last().is_none_or(Line::has_ended) {
            lines.push(Line::new());
        }
        lines.last_mut().expect("just made").take(row);
    }
    lines
        .into_iter()
        .map(|line| SeenLine {
            cells: line.cells(),
            ended: line.has_ended(),
            runs: line
                .runs()
                .iter()
                .map(|run| (run.characters, run.look, run.takes))
                .collect(),
            text: line.text().to_owned(),
        })
        .collect()
}

// A line made late, from the core's cells in runs, against the line
// Flux makes today from the library's rows, a cell at a time: every
// row above the screen and on it.
#[test]
fn a_line_made_late_is_the_line_flux_makes_today() {
    for seed in 0..seeds() {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let pieces = written(seed.wrapping_add(900_000), 40);
        let lines_differ = |bytes: &[u8]| {
            let mut core = Core::new(columns, rows);
            let mut library = Library::new(columns, rows);
            core.read(bytes);
            library.read(bytes);
            if core.buffer().behind().is_some() {
                // The other screen is in front: its rows are no lines.
                return None;
            }
            let held = library.held();
            let theirs: Vec<_> = held.above.iter().chain(&held.front.rows).cloned().collect();
            let (ours, theirs) = (core_s_lines(&core), lines_of(&theirs));
            let at = ours
                .iter()
                .zip(&theirs)
                .position(|(our, their)| our != their)?;
            Some(format!(
                "line {at}: {:#?}\nagainst {:#?}",
                ours.get(at),
                theirs.get(at)
            ))
        };
        if let Some(found) = lines_differ(&joined(&pieces)) {
            let least = fewest(pieces, |bytes| lines_differ(bytes).is_some());
            panic!("seed {seed}, {columns} by {rows}: {least}\n{found}");
        }
    }
}

// One of the things a caller does with no byte read, done to both:
// to the core by its own call, to the library by hand as Flux does
// it today. What differs in the rows taken, if any were.
fn done_by_a_caller(which: u64, pick: u64, core: &mut Core, library: &mut Library) -> Vec<String> {
    let pick = usize::try_from(pick).expect("small");
    let cursor = core.buffer().cursor();
    let (rows, columns) = (
        core.buffer().rows().on_screen(),
        core.buffer().rows().columns(),
    );
    let waiting = core.buffer().rows().waiting();
    let (mut ours, mut theirs) = (Vec::new(), Vec::new());
    match which {
        0 => {
            core.buffer_mut().line_starts_at(cursor.row);
            library.line_starts_at_the_cursor();
        }
        1 => {
            core.buffer_mut().cursor_to_row(pick % rows);
            library.cursor_to_row(pick % rows);
        }
        2 => {
            // As before a shell's erase below a prompt that began
            // above the screen.
            let came = core.buffer_mut().bring_down(pick % (waiting + 1));
            core.buffer_mut().put_cursor(0, 0);
            if came > 0 {
                core.read(b"\x1b[J");
            }
            library.bring_down_and_erase(pick % (waiting + 1));
        }
        3 => {
            // As after a new size: no more than there is room for
            // under the cursor, which may then be put elsewhere.
            let room = (rows - 1 - cursor.row).min(waiting);
            assert_eq!(
                core.buffer_mut().bring_down(pick % (room + 1)),
                pick % (room + 1)
            );
            library.bring_down(pick % (room + 1));
            if pick % 2 == 0 {
                core.buffer_mut()
                    .put_cursor(pick / 2 % rows, pick / 3 % columns);
                library.put_cursor(pick / 2 % rows, pick / 3 % columns);
            }
        }
        4 => {
            let count = if pick % 2 == 0 {
                cursor.row
            } else {
                pick / 2 % (rows + 1)
            };
            ours = core.take_from_the_top(count);
            theirs = library.take_from_the_top(count);
        }
        _ => {
            let count = core.buffer().last_written();
            assert_eq!(count, library.last_written(), "the last row written");
            ours = core.take_from_the_top(count);
            theirs = library.take_from_the_top(count);
            core.buffer_mut().leave_empty();
            library.leave_empty();
        }
    }
    rows_differ(&ours, theirs)
}

fn rows_differ(ours: &[SeenRow], mut theirs: Vec<SeenRow>) -> Vec<String> {
    for cell in theirs.iter_mut().flat_map(|row| row.cells.iter_mut()) {
        cell.joined.clear();
        cell.link = None;
    }
    if ours == theirs {
        return Vec::new();
    }
    let at = ours
        .iter()
        .zip(&theirs)
        .position(|(our, their)| our != their);
    vec![format!(
        "rows taken: {} against {}, the first to differ {at:?}: {:?}\nagainst {:?}",
        ours.len(),
        theirs.len(),
        at.and_then(|at| ours.get(at)),
        at.and_then(|at| theirs.get(at)),
    )]
}

// What Flux does to the screen itself, each against the same done to
// the library's grid by hand: under a pen with a background, so that
// a row blanked in the pen's color shows, and with more written
// after, so that where the cursors and the region were left shows.
#[test]
fn what_a_caller_does_leaves_what_flux_s_own_hands_leave() {
    let mut done = [0_u64; 6];
    for seed in 0..seeds() {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let mut before = written(seed.wrapping_add(1_700_000), 40);
        let after = joined(&before.split_off(30));
        let (which, pick) = (seed / 7 % 6, seed / 42);
        let differ = |bytes: &[u8]| -> Option<Vec<String>> {
            let mut core = Core::new(columns, rows);
            let mut library = Library::new(columns, rows);
            for screen_reads in [bytes, b"\x1b[45m"] {
                core.read(screen_reads);
                library.read(screen_reads);
            }
            if core.buffer().behind().is_some() {
                // Flux does none of this with the other screen in front.
                return None;
            }
            let mut found = done_by_a_caller(which, pick, &mut core, &mut library);
            core.read(&after);
            library.read(&after);
            assert_eq!(
                core.buffer().faults(),
                0,
                "the core's screen lost its place"
            );
            found.extend(
                core.held()
                    .differences(&library.held().less_what_the_core_leaves_out()),
            );
            Some(found)
        };
        let Some(found) = differ(&joined(&before)) else {
            continue;
        };
        done[usize::try_from(which).expect("small")] += 1;
        if !found.is_empty() {
            let least = fewest(before, |bytes| {
                differ(bytes).is_some_and(|still| !still.is_empty())
            });
            panic!(
                "seed {seed}, {columns} by {rows}, doing {which} with {pick}: {least}\nthen {}\n{found:#?}",
                shown(&after)
            );
        }
    }
    assert!(done.iter().all(|times| *times > seeds() / 12), "{done:?}");
}

// Flux does none of this with the other screen in front, and the
// core must still stand it: whatever a caller does there is done to
// that screen alone. The main screen behind it, the rows that wait
// above and where its cursors were left come back as they were, as
// on a twin that no caller touched.
#[test]
fn what_a_caller_does_with_the_other_screen_in_front_leaves_the_main_one() {
    let mut done = 0_u64;
    for seed in 0..seeds() {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let mut before = written(seed.wrapping_add(4_300_000), 40);
        let after = joined(&before.split_off(30));
        let (which, pick) = (seed / 7 % 6, usize::try_from(seed / 42).expect("small"));
        let mut touched = Core::new(columns, rows);
        let mut twin = Core::new(columns, rows);
        for core in [&mut touched, &mut twin] {
            core.read(&joined(&before));
            core.read(b"\x1b[?1049h");
            core.read(&after);
        }
        if touched.buffer().behind().is_none() {
            continue;
        }
        done += 1;
        let buffer = touched.buffer_mut();
        let cursor = buffer.cursor();
        match which {
            0 => buffer.line_starts_at(cursor.row),
            1 => buffer.cursor_to_row(pick % rows),
            2 => {
                assert_eq!(
                    buffer.bring_down(pick),
                    0,
                    "seed {seed}: no row waits there"
                );
                buffer.put_cursor(pick % rows, pick / 3 % columns);
            }
            3 => buffer.put_cursor(pick / 2 % rows, pick / 3 % columns),
            4 => drop(touched.take_from_the_top(pick % (rows + 1))),
            _ => {
                let count = touched.buffer().last_written();
                drop(touched.take_from_the_top(count));
                touched.buffer_mut().leave_empty();
            }
        }
        assert_eq!(touched.buffer().faults(), 0, "seed {seed}");
        for core in [&mut touched, &mut twin] {
            core.read(b"\x1b[?1049l");
        }
        assert_eq!(touched.buffer().faults(), 0, "seed {seed}");
        let found = touched.held().differences(&twin.held());
        assert!(
            found.is_empty(),
            "seed {seed}, {columns} by {rows}, doing {which} with {pick}: {}\nthen {}\n{found:#?}",
            shown(&joined(&before)),
            shown(&after)
        );
    }
    assert!(done > seeds() / 2, "{done}");
}

// What a caller does is marked as what a program writes is.
#[test]
fn what_a_caller_does_is_marked_changed() {
    for seed in 0..seeds() / 4 {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let mut core = Core::new(columns, rows);
        core.read(&joined(&written(seed.wrapping_add(2_900_000), 30)));
        let pick = usize::try_from(seed / 42).expect("small");
        let cursor = core.buffer().cursor();
        let buffer = core.buffer_mut();
        assert_eq!(buffer.take_changed(), Changed::All);
        let before = on_screen(buffer);
        match seed / 7 % 4 {
            0 => buffer.line_starts_at(cursor.row),
            1 => {
                buffer.bring_down(pick);
            }
            2 => {
                buffer.take_from_the_top(pick % (rows + 1), |_| {});
            }
            _ => buffer.leave_empty(),
        }
        let changed = buffer.take_changed();
        let found = unmarked_change(&before, &on_screen(buffer), &changed);
        assert_eq!(found, None, "seed {seed}");
    }
}

// A new size among the pieces of a stream, written as a character no
// piece holds and two more that say the size: so the fewest pieces
// that still fail are found with the sizes among them.
const NEW_SIZE: char = '\u{f8ff}';
const SIZE_FROM: u8 = b'@';

fn new_size(columns: usize, rows: usize) -> String {
    let said = |count: usize| char::from(SIZE_FROM + u8::try_from(count).expect("a small size"));
    format!("\x1b[45m{NEW_SIZE}{}{}\x1b[49m", said(columns), said(rows))
}

enum Part<'a> {
    Written(&'a [u8]),
    Size(usize, usize),
}

fn parts(mut bytes: &[u8]) -> Vec<Part<'_>> {
    let mut mark = [0; 4];
    let mark = NEW_SIZE.encode_utf8(&mut mark).as_bytes();
    let mut found = Vec::new();
    while let Some(at) = bytes.windows(mark.len()).position(|here| here == mark) {
        found.push(Part::Written(&bytes[..at]));
        let said = &bytes[at + mark.len()..];
        let size = |nth: usize| usize::from(said.get(nth).map_or(2, |byte| byte - SIZE_FROM));
        found.push(Part::Size(size(0), size(1)));
        bytes = said.get(2..).unwrap_or_default();
    }
    found.push(Part::Written(bytes));
    found
}

// The library forgets, once a row is made wider, that the row was
// blanked in a color: its next blanking of that row leaves the color
// (it resets a row as far as it was written, and all of it only
// where the last cell is in another color than the pen's). The core
// blanks the row. So here no cell is given a background, and the pen
// has one at each new size alone, where a new row might take it.
fn sets_a_background(piece: &str) -> bool {
    let Some(asked) = piece
        .strip_prefix("\x1b[")
        .and_then(|rest| rest.strip_suffix('m'))
    else {
        return false;
    };
    asked
        .split([';', ':'])
        .filter_map(|number| number.parse::<u16>().ok())
        .any(|number| matches!(number, 40..=49 | 100..=107))
}

fn written_and_resized(seed: u64) -> Vec<String> {
    let mut seeded = Seeded(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) | 1);
    let mut pieces = written(seed.wrapping_add(3_100_000), 40);
    pieces.retain(|piece| !sets_a_background(piece));
    for _ in 0..=seeded.next(5) {
        let size = match seeded.next(8) {
            0 => new_size(2 + seeded.next(3), 1 + seeded.next(3)),
            1 => new_size(40 + seeded.next(50), 1 + seeded.next(30)),
            _ => new_size(2 + seeded.next(24), 1 + seeded.next(9)),
        };
        let at = seeded.next(pieces.len() + 1);
        pieces.insert(at, size);
    }
    pieces
}

fn both_resized(columns: usize, rows: usize, bytes: &[u8]) -> Vec<String> {
    let mut library = Library::new(columns, rows);
    let mut core = Core::new(columns, rows);
    for part in parts(bytes) {
        match part {
            Part::Written(written) => {
                library.read(written);
                core.read(written);
            }
            Part::Size(wide, tall) => {
                library.resize(wide, tall);
                core.resize(wide, tall);
            }
        }
    }
    assert_eq!(
        core.buffer().faults(),
        0,
        "the core's screen lost its place"
    );
    core.held()
        .differences(&library.held().less_what_the_core_leaves_out())
}

// New sizes among what is written, against the library given the
// same: every row on the screen and above it, where each cursor is
// left, the region and the tab stops.
#[test]
fn a_screen_resized_holds_what_the_library_s_holds() {
    for seed in 0..seeds() {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let pieces = written_and_resized(seed);
        let found = both_resized(columns, rows, &joined(&pieces));
        if found.is_empty() {
            continue;
        }
        let least = fewest(pieces, |bytes| {
            !both_resized(columns, rows, bytes).is_empty()
        });
        panic!(
            "seed {seed}, {columns} by {rows}: {}\n{found:#?}",
            sizes_shown(&least)
        );
    }
}

// New sizes with tens of thousands of rows waiting above the screen,
// as a flood leaves them: lines that run on at some widths and not
// at others, every row of them against the library's. Never so many
// rows that the library drops its oldest, which the core does not.
#[test]
fn a_flood_s_rows_resized_are_the_library_s() {
    const LINES: usize = 20_000;
    const SIZES_GONE_THROUGH: [(usize, usize); 6] =
        [(40, 30), (132, 10), (23, 24), (80, 24), (24, 3), (200, 50)];
    let lines = |seeded: &mut Seeded, count: usize| {
        let mut bytes = Vec::new();
        for _ in 0..count {
            for _ in 0..seeded.next(5) {
                bytes.extend_from_slice(seeded.one_of(WORDS).as_bytes());
            }
            bytes.extend_from_slice(b"\r\n");
        }
        bytes
    };
    for through in 1..=SIZES_GONE_THROUGH.len() {
        let mut seeded = Seeded(0x2545_F491_4F6C_DD1D);
        let mut library = Library::new(80, 24);
        let mut core = Core::new(80, 24);
        let flood = lines(&mut seeded, LINES);
        library.read(&flood);
        core.read(&flood);
        for (wide, tall) in SIZES_GONE_THROUGH.into_iter().take(through) {
            library.resize(wide, tall);
            core.resize(wide, tall);
            assert!(
                (LINES / 2..100_000).contains(&library.waiting()),
                "{} rows wait at {wide} by {tall}",
                library.waiting()
            );
            let more = lines(&mut seeded, 50);
            library.read(&more);
            core.read(&more);
        }
        assert_eq!(core.buffer().faults(), 0, "through {through} sizes");
        let found = core
            .held()
            .differences(&library.held().less_what_the_core_leaves_out());
        assert!(
            found.is_empty(),
            "through {through} sizes: {:#?}",
            found.iter().take(5).collect::<Vec<_>>()
        );
    }
}

// A stream with its new sizes written as sizes.
fn sizes_shown(stream: &str) -> String {
    let mut shown = String::new();
    let mut parts = stream.split(NEW_SIZE);
    shown.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let mut said = part
            .chars()
            .map(|one| u32::from(one).saturating_sub(u32::from(SIZE_FROM)));
        let (wide, tall) = (said.next().unwrap_or(0), said.next().unwrap_or(0));
        write!(shown, "[{wide} by {tall}]").expect("a string takes any text");
        shown.extend(part.chars().skip(2));
    }
    shown
}

fn texts(core: &Core) -> Vec<String> {
    let mut lines: Vec<String> = core_s_lines(core)
        .into_iter()
        .map(|line| line.text.trim_end().to_owned())
        .collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

// A screen taken through other sizes and back holds the lines of one
// never resized: no size loses a line or breaks one in two. The
// room at a line's end is not held to this, nor empty lines at the
// foot.
//
// This is of plain text that runs on and line ends, with the cursor
// left after the last of it, as a shell leaves one. It does not hold
// of any stream, and the core does as the library does: the library
// cuts what is past the new width on a row under the cursor's, cuts
// rows at the foot to hold the cursor, and through a width of two
// or three columns has broken a line of wide characters in two.
#[test]
fn a_screen_resized_and_back_holds_the_lines_of_one_never_resized() {
    let mut held = 0_u64;
    for seed in 0..seeds() / 2 {
        let (columns, rows) = SIZES[usize::try_from(seed).expect("small") % SIZES.len()];
        let mut seeded = Seeded(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) | 1);
        let bytes: Vec<u8> = (0_u8..30)
            .map(|_| match seeded.next(5) {
                0 => "\r\n",
                _ => seeded.one_of(WORDS),
            })
            .collect::<String>()
            .into_bytes();
        let mut never = Core::new(columns, rows);
        let mut resized = Core::new(columns, rows);
        never.read(&bytes);
        resized.read(&bytes);
        if never.buffer().behind().is_some() {
            continue;
        }
        let mut sizes = Vec::new();
        for _ in 0..=seeded.next(4) {
            sizes.push((2 + seeded.next(30), rows + seeded.next(6)));
        }
        sizes.push((columns, rows));
        for (wide, tall) in &sizes {
            resized.resize(*wide, *tall);
        }
        assert_eq!(
            texts(&resized),
            texts(&never),
            "seed {seed}, {columns} by {rows}, through {sizes:?}: {}",
            shown(&bytes)
        );
        held += 1;
    }
    assert!(held > seeds() / 4, "{held}");
}

// Where the core does not do as the library does, on purpose: a row
// blanked in a color and then made wider is blank after the next
// blanking, with no color left on it.
#[test]
fn a_row_made_wider_is_blanked_whole() {
    let mut core = Core::new(10, 2);
    core.read(b"\x1b[3B\x1b[42m\r\n\x1b8");
    core.resize(18, 4);
    core.read(b"\x1bc");
    let rows = core.buffer().rows();
    for row in 0..rows.on_screen() {
        let cells = rows.cells(row).expect("a row of the screen");
        assert!(
            cells.iter().all(|cell| cell.is_empty()),
            "row {row}: {cells:?}"
        );
    }
}

// A new size leaves every row changed, and what waits counted from
// there.
#[test]
fn a_new_size_is_marked_changed_and_counted_afresh() {
    let mut core = Core::new(10, 3);
    core.read(b"one\r\ntwo\r\nthree\r\nfour\r\nfive");
    let buffer = core.buffer_mut();
    assert_eq!(buffer.take_changed(), Changed::All);
    assert_eq!(buffer.take_changed(), Changed::Rows(Vec::new()));
    buffer.resize(10, 2);
    assert_eq!(buffer.take_changed(), Changed::All);
    buffer.resize(4, 2);
    assert_eq!(buffer.take_changed(), Changed::All);
    buffer.resize(4, 2);
    assert_eq!(
        buffer.take_changed(),
        Changed::Rows(Vec::new()),
        "the same size is no change"
    );
    let waiting = buffer.rows().waiting() * buffer.rows().columns();
    assert_eq!(buffer.cells_waiting(), waiting);
    assert_eq!(buffer.passed(waiting), 0);
    assert_eq!(buffer.passed(waiting - 4), 4);
}
