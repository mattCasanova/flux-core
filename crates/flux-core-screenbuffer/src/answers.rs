use flux_core_parser::{Mode, PrivateMode};

use crate::constants::{
    ALL_IS_WELL, IDENTITY, MODE_RESET, MODE_SET, MODE_UNKNOWN, PLACE_ASKED, SECOND_IDENTITY,
    SECOND_IDENTITY_ASKED, STATUS_ASKED,
};
use crate::modes::Modes;
use crate::screenbuffer::ScreenBuffer;

// What a program asked that is owed an answer. The screen writes to
// nobody: its caller takes these and writes each back to the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    // Bytes to write back as they are.
    Bytes(String),
    // What a color is. The answer is `ESC ]`, the prefix, the color
    // as whoever draws the screen has it, and the ending. The screen
    // holds only the colors a program has set.
    Color {
        index: usize,
        prefix: String,
        ends_with: String,
    },
    // The screen's size in pixels, which the screen does not know.
    SizeInPixels,
}

fn say(buffer: &mut ScreenBuffer, bytes: String) {
    buffer.answers.push(Answer::Bytes(bytes));
}

pub(crate) fn identify(buffer: &mut ScreenBuffer, intermediate: Option<char>) {
    match intermediate {
        None => say(buffer, IDENTITY.to_owned()),
        Some(SECOND_IDENTITY_ASKED) => say(buffer, SECOND_IDENTITY.to_owned()),
        Some(_) => {}
    }
}

pub(crate) fn device_status(buffer: &mut ScreenBuffer, asked: u16) {
    match asked {
        STATUS_ASKED => say(buffer, ALL_IS_WELL.to_owned()),
        PLACE_ASKED => {
            let (row, column) = (buffer.cursor.row + 1, buffer.cursor.column + 1);
            say(buffer, format!("\x1b[{row};{column}R"));
        }
        _ => {}
    }
}

const fn state(on: bool) -> u8 {
    if on { MODE_SET } else { MODE_RESET }
}

pub(crate) fn mode(buffer: &mut ScreenBuffer, mode: Mode) {
    let state = match mode {
        Mode::Insert => state(buffer.modes.has(Modes::INSERT)),
        Mode::LineFeedNewLine => state(buffer.modes.has(Modes::LINE_FEED_NEW_LINE)),
        Mode::Unknown(_) => MODE_UNKNOWN,
    };
    say(buffer, format!("\x1b[{};{state}$y", mode.number()));
}

pub(crate) fn private_mode(buffer: &mut ScreenBuffer, mode: PrivateMode) {
    let state = match mode {
        PrivateMode::ColumnMode | PrivateMode::Unknown(_) => MODE_UNKNOWN,
        PrivateMode::SyncUpdate => MODE_RESET,
        // No program asked: the cursor is taken not to blink.
        PrivateMode::BlinkingCursor => state(buffer.cursor_asked.blinks.unwrap_or(false)),
        kept => state(bit(kept).is_some_and(|bit| buffer.modes.has(bit))),
    };
    say(buffer, format!("\x1b[?{};{state}$y", mode.number()));
}

// The bit a private mode is kept as, where it is kept as one.
pub(crate) const fn bit(mode: PrivateMode) -> Option<Modes> {
    Some(match mode {
        PrivateMode::CursorKeys => Modes::APP_CURSOR,
        PrivateMode::Origin => Modes::ORIGIN,
        PrivateMode::LineWrap => Modes::WRAP,
        PrivateMode::ShowCursor => Modes::SHOW_CURSOR,
        PrivateMode::ReportMouseClicks => Modes::MOUSE_CLICKS,
        PrivateMode::ReportCellMouseMotion => Modes::MOUSE_DRAG,
        PrivateMode::ReportAllMouseMotion => Modes::MOUSE_MOTION,
        PrivateMode::ReportFocusInOut => Modes::FOCUS_IN_OUT,
        PrivateMode::Utf8Mouse => Modes::UTF8_MOUSE,
        PrivateMode::SgrMouse => Modes::SGR_MOUSE,
        PrivateMode::AlternateScroll => Modes::ALTERNATE_SCROLL,
        PrivateMode::UrgencyHints => Modes::URGENCY_HINTS,
        PrivateMode::SwapScreenAndSetRestoreCursor => Modes::OTHER_SCREEN,
        PrivateMode::BracketedPaste => Modes::BRACKETED_PASTE,
        PrivateMode::ColumnMode
        | PrivateMode::BlinkingCursor
        | PrivateMode::SyncUpdate
        | PrivateMode::Unknown(_) => return None,
    })
}

pub(crate) fn size_in_cells(buffer: &mut ScreenBuffer) {
    let (rows, columns) = (buffer.rows.on_screen(), buffer.rows.columns());
    say(buffer, format!("\x1b[8;{rows};{columns}t"));
}
