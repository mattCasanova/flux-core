use flux_core_parser::Charset;

use crate::cell::{Cell, Kind};
use crate::constants::{FIRST_PRINTABLE, LAST_PRINTABLE};
use crate::screen::Screen;
use crate::write::write;

// A run of printable ASCII. As much of it as can be is written
// straight into the row's cells; the rest goes the plain way, a
// character at a time, and the plain way is the judge of the
// straight one: a test holds a screen with the straight way shut to
// one with it open.
pub(crate) fn ascii(screen: &mut Screen, run: &[u8]) {
    let mut rest = run;
    while let Some((&first, after)) = rest.split_first() {
        let straight = fits_straight(screen, rest.len());
        if straight == 0 {
            write(screen, char::from(first));
            rest = after;
            continue;
        }
        let (now, later) = rest.split_at_checked(straight).unwrap_or((rest, &[]));
        let pen = Cell::new(' ', Kind::Ordinary, screen.cursor.pen);
        let stored = screen
            .rows
            .write_run(screen.cursor.row, screen.cursor.column, now, pen);
        screen.done(stored);
        screen.cursor.column += now.len();
        screen.straight += 1;
        rest = later;
    }
}

// A run that may hold characters past ASCII: its stretches of ASCII
// are written as runs, and the others the plain way.
pub(crate) fn text(screen: &mut Screen, run: &str) {
    let mut rest = run;
    while !rest.is_empty() {
        let plain = rest
            .bytes()
            .position(|byte| !printable(byte))
            .unwrap_or(rest.len());
        let (now, later) = rest.split_at_checked(plain).unwrap_or((rest, ""));
        ascii(screen, now.as_bytes());
        let mut characters = later.chars();
        if let Some(character) = characters.next() {
            write(screen, character);
        }
        rest = characters.as_str();
    }
}

fn printable(byte: u8) -> bool {
    (FIRST_PRINTABLE..=LAST_PRINTABLE).contains(&u32::from(byte))
}

// How many of a run's bytes may be written straight from the cursor
// on: none where the plain way would do more than store a cell for
// the first of them.
//
// The straight way stops before the last column, so it never wraps,
// never leaves a wrap owed and never touches a row's wrap. It is not
// taken with a wrap owed, under the line-drawing set, or where the
// run's first cell is the spare half of a wide character; and it
// ends before a wide character whose spare half lies past the run.
// In the first two columns a wide character under the run can leave
// a mark on the row before, which the plain way takes off.
fn fits_straight(screen: &Screen, wanted: usize) -> usize {
    let (row, column) = (screen.cursor.row, screen.cursor.column);
    if !screen.quick
        || screen.cursor.wrap_owed
        || screen.cursor.charsets.get(screen.in_use) != Some(&Charset::Ascii)
    {
        return 0;
    }
    let most = screen.last_column().saturating_sub(column).min(wanted);
    let Some(cells) = screen
        .rows
        .cells(row)
        .and_then(|cells| cells.get(column..column + most))
    else {
        return 0;
    };
    let wide_at_the_start = column <= 1
        && cells
            .iter()
            .take(2 - column)
            .any(|cell| cell.kind() != Kind::Ordinary);
    match (cells.first(), cells.last()) {
        (Some(first), _) if first.kind() == Kind::WideSpare || wide_at_the_start => 0,
        (_, Some(last)) if last.kind() == Kind::Wide => most - 1,
        _ => most,
    }
}
