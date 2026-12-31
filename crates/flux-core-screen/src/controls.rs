use crate::lines::{scroll_down_from, scroll_up_from};
use crate::screen::Screen;
use crate::write::wrap;

pub(crate) fn line_feed(screen: &mut Screen) {
    let next = screen.cursor.row + 1;
    if next == screen.region.end {
        scroll_up_from(screen, screen.region.start, 1);
    } else if next < screen.rows.on_screen() {
        screen.cursor.row = next;
    } else {
        // On the last row and under the region: it stays.
    }
}

pub(crate) fn reverse_line_feed(screen: &mut Screen) {
    if screen.cursor.row == screen.region.start {
        scroll_down_from(screen, screen.region.start, 1);
    } else {
        screen.cursor.row = screen.cursor.row.saturating_sub(1);
    }
}

pub(crate) const fn carriage_return(screen: &mut Screen) {
    screen.cursor.column = 0;
    screen.cursor.wrap_owed = false;
}

pub(crate) const fn backspace(screen: &mut Screen) {
    if screen.cursor.column > 0 {
        screen.cursor.column -= 1;
        screen.cursor.wrap_owed = false;
    }
}

// A tab is written as the library writes it: the tab character
// into the cell under the cursor where that holds a blank, and
// the cursor moved to the next stop with the cells between left
// as they were.
pub(crate) fn tab(screen: &mut Screen, count: u16) {
    if screen.cursor.wrap_owed {
        wrap(screen);
        return;
    }
    for _ in 0..count {
        let under = screen.under_the_cursor();
        if matches!(under.character(), None | Some(' ')) {
            let tab = under.lettered(screen.drawn('\t'));
            let stored = screen
                .rows
                .put(screen.cursor.row, screen.cursor.column, tab);
            screen.done(stored);
        }
        while screen.cursor.column < screen.last_column() {
            screen.cursor.column += 1;
            if screen.tabs.get(screen.cursor.column) == Some(&true) {
                break;
            }
        }
    }
}
