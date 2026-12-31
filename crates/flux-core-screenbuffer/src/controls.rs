use crate::lines::{scroll_down_from, scroll_up_from};
use crate::screenbuffer::ScreenBuffer;
use crate::write::wrap;

pub(crate) fn line_feed(buffer: &mut ScreenBuffer) {
    let next = buffer.cursor.row + 1;
    if next == buffer.region.end {
        scroll_up_from(buffer, buffer.region.start, 1);
    } else if next < buffer.rows.on_screen() {
        buffer.cursor.row = next;
    } else {
        // On the last row and under the region: it stays.
    }
}

pub(crate) fn reverse_line_feed(buffer: &mut ScreenBuffer) {
    if buffer.cursor.row == buffer.region.start {
        scroll_down_from(buffer, buffer.region.start, 1);
    } else {
        buffer.cursor.row = buffer.cursor.row.saturating_sub(1);
    }
}

pub(crate) const fn carriage_return(buffer: &mut ScreenBuffer) {
    buffer.cursor.column = 0;
    buffer.cursor.wrap_owed = false;
}

pub(crate) const fn backspace(buffer: &mut ScreenBuffer) {
    if buffer.cursor.column > 0 {
        buffer.cursor.column -= 1;
        buffer.cursor.wrap_owed = false;
    }
}

// A tab is written as the library writes it: the tab character
// into the cell under the cursor where that holds a blank, and
// the cursor moved to the next stop with the cells between left
// as they were.
pub(crate) fn tab(buffer: &mut ScreenBuffer, count: u16) {
    if buffer.cursor.wrap_owed {
        wrap(buffer);
        return;
    }
    for _ in 0..count {
        let under = buffer.under_the_cursor();
        if matches!(under.character(), None | Some(' ')) {
            let tab = under.lettered(buffer.drawn('\t'));
            let stored = buffer
                .rows
                .put(buffer.cursor.row, buffer.cursor.column, tab);
            buffer.done(stored);
        }
        while buffer.cursor.column < buffer.last_column() {
            buffer.cursor.column += 1;
            if buffer.tabs.get(buffer.cursor.column) == Some(&true) {
                break;
            }
        }
    }
}
