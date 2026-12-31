#![cfg(test)]

// The judge's screen is the library's, fed by the core's parser. Two
// things are held here: that what it is seen to hold is the same
// however the bytes are cut into reads, and that each thing a screen
// holds which no cell shows is in fact seen.

use flux_core_judge::{Cut, mix, pieces};
use flux_core_screenbuffer::{Kind, Paint};
use flux_core_screenbuffer_judge::{Held, Library};

fn held(columns: usize, rows: usize, bytes: &[u8], cut: Cut) -> Held {
    let mut library = Library::new(columns, rows);
    for piece in pieces(bytes, cut) {
        library.read(piece);
    }
    library.held()
}

fn after(bytes: &[u8]) -> Held {
    held(10, 5, bytes, Cut::Whole)
}

#[test]
fn the_same_is_held_however_the_bytes_are_cut() {
    for seed in 0..400_u64 {
        let bytes = mix(seed, 60);
        let whole = held(20, 6, &bytes, Cut::Whole);
        for cut in [
            Cut::Each(1),
            Cut::Each(3),
            Cut::Each(7),
            Cut::At(bytes.len() / 2),
        ] {
            assert_eq!(held(20, 6, &bytes, cut), whole, "seed {seed}, {cut:?}");
        }
    }
}

#[test]
fn a_new_screen_holds_nothing() {
    let new = after(b"");
    assert_eq!(new.front.rows.len(), 5);
    assert!(
        new.front
            .rows
            .iter()
            .all(|row| row.text() == " ".repeat(10))
    );
    assert_eq!(new.region, 0..5);
    assert_eq!(new.tab_stops, vec![0, 8]);
    assert_eq!((new.title, new.title_stack), (None, vec![]));
    assert_eq!((new.charset_in_use, new.cursor_style), (0, None));
    assert!(new.palette.is_empty() && new.above.is_empty() && new.behind.is_none());
}

#[test]
fn cells_and_the_rows_above_are_seen() {
    let seen = after(b"one\r\ntwo\r\n\r\n\r\n\r\n\x1b[1;31m\xe4\xb8\xad");
    assert_eq!(seen.above.len(), 1);
    assert_eq!(seen.above[0].text().trim_end(), "one");
    assert_eq!(seen.front.rows[0].text().trim_end(), "two");
    let wide = &seen.front.rows[4].cells[0];
    assert_eq!((wide.character, wide.kind), ('中', Kind::Wide));
    assert_eq!(wide.look.foreground, Paint::Named(1));
    assert_eq!(seen.front.rows[4].cells[1].kind, Kind::WideSpare);
}

#[test]
fn a_wrap_owed_is_seen() {
    let full = after(b"0123456789");
    assert!(full.front.cursor.wrap_owed);
    assert_eq!(full.front.cursor.column, 9);
    assert!(!after(b"012345678").front.cursor.wrap_owed);
    let wrapped = after(b"0123456789x");
    assert!(wrapped.front.rows[0].wraps && !wrapped.front.rows[1].wraps);
}

#[test]
fn the_pen_is_seen_with_no_cell_written() {
    let red = after(b"\x1b[41m");
    assert_eq!(red.front.cursor.pen.background, Paint::Named(1));
    assert_eq!(after(b"").front.cursor.pen.background, Paint::Default);
    let saved = after(b"\x1b[41m\x1b7\x1b[0m");
    assert_eq!(saved.front.saved.pen.background, Paint::Named(1));
    assert_eq!(saved.front.cursor.pen.background, Paint::Default);
}

#[test]
fn the_sets_of_characters_are_seen() {
    assert_eq!(
        after(b"\x1b(0").front.cursor.line_drawing,
        [true, false, false, false]
    );
    assert_eq!(
        after(b"\x1b)0").front.cursor.line_drawing,
        [false, true, false, false]
    );
    assert_eq!(after(b"\x0e").charset_in_use, 1);
    assert_eq!(after(b"\x0e\x0f").charset_in_use, 0);
}

#[test]
fn tab_stops_and_the_region_are_seen() {
    assert_eq!(after(b"abc\x1bH").tab_stops, vec![0, 3, 8]);
    assert_eq!(after(b"\x1b[3g").tab_stops, Vec::<usize>::new());
    assert_eq!(after(b"\x1b[2;4r").region, 1..4);
    assert_eq!(after(b"\x1b[2;4r\x1b[r").region, 0..5);
}

#[test]
fn the_title_and_those_put_by_are_seen() {
    let titled = after(b"\x1b]2;one\x07\x1b[22t\x1b]2;two\x07\x1b[22t\x1b]2;three\x07");
    assert_eq!(titled.title.as_deref(), Some("three"));
    assert_eq!(
        titled.title_stack,
        vec![Some("one".to_owned()), Some("two".to_owned())]
    );
    assert_eq!(after(b"\x1b[22t").title_stack, vec![None]);
}

#[test]
fn the_screen_behind_is_seen() {
    let other = after(b"Z\x1b[?1049hQ");
    assert_eq!(other.front.rows[0].text().trim(), "Q");
    let behind = other.behind.expect("the first screen, behind");
    assert_eq!(behind.rows[0].text().trim_end(), "Z");
    assert!(after(b"Z\x1b[?1049hQ\x1b[?1049l").behind.is_none());
}

#[test]
fn the_palette_the_style_and_the_answers_are_seen() {
    let colored = after(b"\x1b]4;3;rgb:10/20/30\x07");
    assert_eq!(colored.palette, vec![(3, [0x10, 0x20, 0x30])]);
    let styled = after(b"\x1b[4 q");
    assert_eq!(styled.cursor_style, Some(("Underline".to_owned(), false)));
    let asked = after(b"ab\x1b[6n\x07");
    assert_eq!(asked.answered, vec!["\x1b[1;3R".to_owned()]);
    assert_eq!(asked.bells, 1);
    assert_ne!(after(b"\x1b[?25l").modes, after(b"").modes);
}
