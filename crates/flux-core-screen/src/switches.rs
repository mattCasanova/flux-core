use std::mem;

use flux_core_parser::{Mode, PrivateMode};

use crate::answers::bit;
use crate::cursor::Cursor;
use crate::erase::rows_blanked;
use crate::modes::Modes;
use crate::moves::{go_to, set_region};
use crate::screen::{CursorAsked, Screen, tab_stops_at_first};

pub(crate) const fn mode(screen: &mut Screen, mode: Mode, on: bool) {
    let bit = match mode {
        Mode::Insert => Modes::INSERT,
        Mode::LineFeedNewLine => Modes::LINE_FEED_NEW_LINE,
        Mode::Unknown(_) => return,
    };
    screen.modes = screen.modes.turned(bit, on);
}

pub(crate) fn private_mode(screen: &mut Screen, mode: PrivateMode, on: bool) {
    match mode {
        PrivateMode::SwapScreenAndSetRestoreCursor => {
            if on != screen.modes.has(Modes::OTHER_SCREEN) {
                to_the_other_screen(screen);
            }
        }
        PrivateMode::Origin => {
            screen.modes = screen.modes.turned(Modes::ORIGIN, on);
            if on {
                go_to(screen, 0, 0);
            }
        }
        // The screen keeps its width. What else a change of width
        // does is done: the region is the whole screen again, and
        // the screen is blank.
        PrivateMode::ColumnMode => {
            set_region(screen, 1, None);
            rows_blanked(screen, 0..screen.rows.on_screen());
        }
        PrivateMode::BlinkingCursor => screen.cursor_asked.blinks = Some(on),
        // A program has one way of being told of the mouse at a
        // time, and one way of its being written.
        PrivateMode::ReportMouseClicks
        | PrivateMode::ReportCellMouseMotion
        | PrivateMode::ReportAllMouseMotion => turned(screen, mode, on, Modes::ANY_MOUSE),
        PrivateMode::SgrMouse => turned(screen, mode, on, Modes::UTF8_MOUSE),
        PrivateMode::Utf8Mouse => turned(screen, mode, on, Modes::SGR_MOUSE),
        _ => turned(screen, mode, on, Modes::NONE),
    }
}

// A mode kept as a bit and nothing more. Turned on, it turns off
// those that cannot be on beside it.
const fn turned(screen: &mut Screen, mode: PrivateMode, on: bool, not_beside: Modes) {
    let Some(bit) = bit(mode) else {
        return;
    };
    if on {
        screen.modes = screen.modes.without(not_beside);
    }
    screen.modes = screen.modes.turned(bit, on);
}

const fn sides_swapped(screen: &mut Screen) {
    mem::swap(&mut screen.rows, &mut screen.behind.rows);
    mem::swap(&mut screen.cursor, &mut screen.behind.cursor);
    mem::swap(&mut screen.saved, &mut screen.behind.saved);
}

// To the other screen, or back from it. On the way there the other
// screen is emptied and takes the cursor as it is, and the first
// screen's saved cursor becomes its cursor. On the way back nothing
// is changed: the first screen is as it was left.
fn to_the_other_screen(screen: &mut Screen) {
    let going = !screen.modes.has(Modes::OTHER_SCREEN);
    if going {
        screen.behind.cursor = screen.cursor;
        screen.saved = screen.cursor;
    }
    sides_swapped(screen);
    screen.modes = screen.modes.turned(Modes::OTHER_SCREEN, going);
    if going {
        rows_blanked(screen, 0..screen.rows.on_screen());
    }
}

// Both screens as new, and the rows that wait gone. The colors a
// program set are kept, as the library keeps them, and so are the
// answers owed.
pub(crate) fn reset(screen: &mut Screen) {
    if screen.modes.has(Modes::OTHER_SCREEN) {
        sides_swapped(screen);
    }
    screen.modes = Modes::AT_FIRST;
    screen.in_use = 0;
    screen.cursor_asked = CursorAsked::default();
    screen.title = None;
    screen.title_stack.clear();
    screen.tabs = tab_stops_at_first(screen.rows.columns());
    screen.region = 0..screen.rows.on_screen();
    side_as_new(screen);
    sides_swapped(screen);
    side_as_new(screen);
    sides_swapped(screen);
}

fn side_as_new(screen: &mut Screen) {
    screen.rows.let_go(usize::MAX);
    screen.cursor = Cursor::default();
    screen.saved = Cursor::default();
    rows_blanked(screen, 0..screen.rows.on_screen());
}
