use std::mem;

use flux_core_parser::{Mode, PrivateMode};

use crate::answers::bit;
use crate::cursor::Cursor;
use crate::erase::rows_blanked;
use crate::modes::Modes;
use crate::moves::tab_stops_at_first;
use crate::moves::{go_to, set_region};
use crate::screenbuffer::{CursorAsked, ScreenBuffer};

pub(crate) const fn mode(buffer: &mut ScreenBuffer, mode: Mode, on: bool) {
    let bit = match mode {
        Mode::Insert => Modes::INSERT,
        Mode::LineFeedNewLine => Modes::LINE_FEED_NEW_LINE,
        Mode::Unknown(_) => return,
    };
    buffer.modes = buffer.modes.turned(bit, on);
}

pub(crate) fn private_mode(buffer: &mut ScreenBuffer, mode: PrivateMode, on: bool) {
    match mode {
        PrivateMode::SwapScreenAndSetRestoreCursor => {
            if on != buffer.modes.has(Modes::OTHER_SCREEN) {
                to_the_other_screen(buffer);
            }
        }
        PrivateMode::Origin => {
            buffer.modes = buffer.modes.turned(Modes::ORIGIN, on);
            if on {
                go_to(buffer, 0, 0);
            }
        }
        // The screen keeps its width. What else a change of width
        // does is done: the region is the whole screen again, and
        // the screen is blank.
        PrivateMode::ColumnMode => {
            set_region(buffer, 1, None);
            rows_blanked(buffer, 0..buffer.rows.on_screen());
        }
        PrivateMode::BlinkingCursor => buffer.cursor_asked.blinks = Some(on),
        // A program has one way of being told of the mouse at a
        // time, and one way of its being written.
        PrivateMode::ReportMouseClicks
        | PrivateMode::ReportCellMouseMotion
        | PrivateMode::ReportAllMouseMotion => turned(buffer, mode, on, Modes::ANY_MOUSE),
        PrivateMode::SgrMouse => turned(buffer, mode, on, Modes::UTF8_MOUSE),
        PrivateMode::Utf8Mouse => turned(buffer, mode, on, Modes::SGR_MOUSE),
        _ => turned(buffer, mode, on, Modes::NONE),
    }
}

// A mode kept as a bit and nothing more. Turned on, it turns off
// those that cannot be on beside it.
const fn turned(buffer: &mut ScreenBuffer, mode: PrivateMode, on: bool, not_beside: Modes) {
    let Some(bit) = bit(mode) else {
        return;
    };
    if on {
        buffer.modes = buffer.modes.without(not_beside);
    }
    buffer.modes = buffer.modes.turned(bit, on);
}

const fn sides_swapped(buffer: &mut ScreenBuffer) {
    mem::swap(&mut buffer.rows, &mut buffer.behind.rows);
    mem::swap(&mut buffer.cursor, &mut buffer.behind.cursor);
    mem::swap(&mut buffer.saved, &mut buffer.behind.saved);
    buffer.rows.all_changed();
}

// To the other screen, or back from it. On the way there the other
// screen is emptied and takes the cursor as it is, and the first
// screen's saved cursor becomes its cursor. On the way back nothing
// is changed: the first screen is as it was left.
fn to_the_other_screen(buffer: &mut ScreenBuffer) {
    let going = !buffer.modes.has(Modes::OTHER_SCREEN);
    if going {
        buffer.behind.cursor = buffer.cursor;
        buffer.saved = buffer.cursor;
    }
    sides_swapped(buffer);
    buffer.modes = buffer.modes.turned(Modes::OTHER_SCREEN, going);
    if going {
        rows_blanked(buffer, 0..buffer.rows.on_screen());
    }
}

// Both screens as new, and the rows that wait gone. The colors a
// program set are kept, as the library keeps them, and so are the
// answers owed.
pub(crate) fn reset(buffer: &mut ScreenBuffer) {
    if buffer.modes.has(Modes::OTHER_SCREEN) {
        sides_swapped(buffer);
    }
    buffer.modes = Modes::AT_FIRST;
    buffer.in_use = 0;
    buffer.cursor_asked = CursorAsked::default();
    buffer.title = None;
    buffer.title_stack.clear();
    buffer.tabs = tab_stops_at_first(buffer.rows.columns());
    buffer.region = 0..buffer.rows.on_screen();
    side_as_new(buffer);
    sides_swapped(buffer);
    side_as_new(buffer);
    sides_swapped(buffer);
}

fn side_as_new(buffer: &mut ScreenBuffer) {
    buffer.rows.let_go(usize::MAX);
    buffer.cursor = Cursor::default();
    buffer.saved = Cursor::default();
    rows_blanked(buffer, 0..buffer.rows.on_screen());
}
