use std::ops::Range;

use alacritty_terminal::term::TermMode;
use flux_core_parser::{Charset, CursorShape};
use flux_core_screenbuffer::{Answer, Cell, Cursor, Modes, Rows, ScreenBuffer};

use crate::constants::{CELL_HEIGHT, CELL_WIDTH, COLOR_ANSWERED, COLORS, NONE_ASKED};
use crate::held::{Held, SeenCell, SeenCursor, SeenRow, SeenScreen};

// The core's modes beside the library's names for them.
const MODES: [(Modes, TermMode); 17] = [
    (Modes::SHOW_CURSOR, TermMode::SHOW_CURSOR),
    (Modes::APP_CURSOR, TermMode::APP_CURSOR),
    (Modes::APP_KEYPAD, TermMode::APP_KEYPAD),
    (Modes::MOUSE_CLICKS, TermMode::MOUSE_REPORT_CLICK),
    (Modes::BRACKETED_PASTE, TermMode::BRACKETED_PASTE),
    (Modes::SGR_MOUSE, TermMode::SGR_MOUSE),
    (Modes::MOUSE_MOTION, TermMode::MOUSE_MOTION),
    (Modes::WRAP, TermMode::LINE_WRAP),
    (Modes::LINE_FEED_NEW_LINE, TermMode::LINE_FEED_NEW_LINE),
    (Modes::ORIGIN, TermMode::ORIGIN),
    (Modes::INSERT, TermMode::INSERT),
    (Modes::FOCUS_IN_OUT, TermMode::FOCUS_IN_OUT),
    (Modes::OTHER_SCREEN, TermMode::ALT_SCREEN),
    (Modes::MOUSE_DRAG, TermMode::MOUSE_DRAG),
    (Modes::UTF8_MOUSE, TermMode::UTF8_MOUSE),
    (Modes::ALTERNATE_SCROLL, TermMode::ALTERNATE_SCROLL),
    (Modes::URGENCY_HINTS, TermMode::URGENCY_HINTS),
];

// What the core's screen holds, in the same values the library's is
// seen in.
pub(crate) fn held(buffer: &ScreenBuffer, bells: u64) -> Held {
    let rows = buffer.rows();
    let last_column = rows.columns() - 1;
    let front = seen_screen(rows, buffer.cursor(), buffer.saved_cursor());
    let behind = buffer
        .behind()
        .map(|side| seen_screen(side.rows(), side.cursor(), side.saved_cursor()));
    let first = buffer.behind().map_or(rows, |side| side.rows());
    Held {
        front,
        behind,
        above: above(first),
        modes: modes(buffer.modes()),
        charset_in_use: u8::try_from(buffer.charset_in_use()).unwrap_or(u8::MAX),
        tab_stops: buffer
            .tab_stops()
            .into_iter()
            .filter(|stop| *stop < last_column)
            .collect(),
        region: seen_region(buffer.region()),
        title: buffer.title().map(str::to_owned),
        title_stack: buffer.title_stack().to_vec(),
        palette: (0..COLORS)
            .filter_map(|index| {
                let color = buffer.color(index)?;
                Some((index, [color.red, color.green, color.blue]))
            })
            .collect(),
        cursor_style: cursor_style(buffer),
        answered: buffer
            .answers()
            .iter()
            .map(|answer| answered(answer, rows))
            .collect(),
        bells: usize::try_from(bells).unwrap_or(usize::MAX),
    }
}

fn modes(modes: Modes) -> String {
    let named = MODES
        .iter()
        .filter(|(ours, _)| modes.has(*ours))
        .fold(TermMode::empty(), |all, (_, theirs)| all | *theirs);
    format!("{named:?}")
}

// The library is told a style no program can ask for is its own, so
// that "none asked" can be seen: where the core has nothing asked,
// that style's half stands in.
fn cursor_style(buffer: &ScreenBuffer) -> Option<(String, bool)> {
    let asked = buffer.cursor_asked();
    let shape = match asked.shape {
        None => format!("{:?}", NONE_ASKED.shape),
        Some(CursorShape::Block) => "Block".to_owned(),
        Some(CursorShape::Underline) => "Underline".to_owned(),
        Some(CursorShape::Beam) => "Beam".to_owned(),
    };
    let style = (shape, asked.blinks.unwrap_or(NONE_ASKED.blinking));
    let none = (format!("{:?}", NONE_ASKED.shape), NONE_ASKED.blinking);
    (style != none).then_some(style)
}

// An answer as the library's listener writes it down.
pub(crate) fn answered(answer: &Answer, rows: &Rows) -> String {
    match answer {
        Answer::Bytes(bytes) => bytes.clone(),
        Answer::Color {
            index,
            prefix,
            ends_with,
        } => {
            let (red, green, blue) = (COLOR_ANSWERED.r, COLOR_ANSWERED.g, COLOR_ANSWERED.b);
            format!(
                "color {index}: \x1b]{prefix};rgb:{red:02x}{red:02x}/{green:02x}{green:02x}/{blue:02x}{blue:02x}{ends_with}"
            )
        }
        Answer::SizeInPixels => {
            let height = rows.on_screen() * usize::from(CELL_HEIGHT);
            let width = rows.columns() * usize::from(CELL_WIDTH);
            format!("\x1b[4;{height};{width}t")
        }
    }
}

fn seen_screen(rows: &Rows, cursor: Cursor, saved: Cursor) -> SeenScreen {
    SeenScreen {
        rows: (0..rows.on_screen())
            .filter_map(|row| Some(seen_row(rows.cells(row)?, rows.wraps(row)?)))
            .collect(),
        cursor: seen_cursor(cursor),
        saved: seen_cursor(saved),
    }
}

fn above(rows: &Rows) -> Vec<SeenRow> {
    (0..rows.waiting())
        .filter_map(|nth| Some(seen_row(rows.waiting_cells(nth)?, rows.waiting_wraps(nth)?)))
        .collect()
}

pub(crate) fn seen_row(cells: &[Cell], wraps: bool) -> SeenRow {
    SeenRow {
        cells: cells
            .iter()
            .map(|cell| SeenCell {
                character: cell.character().unwrap_or(' '),
                kind: cell.kind(),
                look: cell.look(),
                joined: Vec::new(),
                link: None,
            })
            .collect(),
        wraps,
    }
}

fn seen_cursor(cursor: Cursor) -> SeenCursor {
    SeenCursor {
        row: cursor.row,
        column: cursor.column,
        pen: cursor.pen.look(),
        wrap_owed: cursor.wrap_owed,
        line_drawing: cursor
            .charsets
            .map(|charset| charset == Charset::LineDrawing),
    }
}

// The library's region is found by where its cursor may go, and a
// region of no rows (one asked for wholly past the screen) is seen
// that way as the row before its end.
fn seen_region(region: Range<usize>) -> Range<usize> {
    if region.is_empty() {
        region.end.saturating_sub(1)..region.end
    } else {
        region
    }
}
