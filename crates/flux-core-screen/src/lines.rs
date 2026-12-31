use crate::modes::Modes;
use crate::screen::Screen;

// The rows from `first` to the region's foot move up. Those that
// leave the top of the first screen itself go to wait; those that
// leave a row lower down, or the other screen, are gone.
pub(crate) fn scroll_up_from(screen: &mut Screen, first: usize, count: usize) {
    let count = count.min(screen.region.len());
    let rows = first..screen.region.end;
    if rows.is_empty() || count == 0 {
        return;
    }
    let kept = first == 0 && !screen.modes.has(Modes::OTHER_SCREEN);
    let scrolled = screen.rows.scroll_up(rows, count, screen.blank(), kept);
    screen.done(scrolled);
}

pub(crate) fn scroll_down_from(screen: &mut Screen, first: usize, count: usize) {
    let rows = first..screen.region.end;
    let count = count.min(screen.region.len()).min(rows.len());
    if rows.is_empty() || count == 0 {
        return;
    }
    let scrolled = screen.rows.scroll_down(rows, count, screen.blank());
    screen.done(scrolled);
}

pub(crate) fn insert_lines(screen: &mut Screen, count: usize) {
    let row = screen.cursor.row;
    if screen.region.contains(&row) {
        scroll_down_from(screen, row, count);
    }
}
