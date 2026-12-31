use crate::modes::Modes;
use crate::screenbuffer::ScreenBuffer;

// The rows from `first` to the region's foot move up. Those that
// leave the top of the first screen itself go to wait; those that
// leave a row lower down, or the other screen, are gone.
pub(crate) fn scroll_up_from(buffer: &mut ScreenBuffer, first: usize, count: usize) {
    let count = count.min(buffer.region.len());
    let rows = first..buffer.region.end;
    if rows.is_empty() || count == 0 {
        return;
    }
    let kept = first == 0 && !buffer.modes.has(Modes::OTHER_SCREEN);
    let scrolled = buffer.rows.scroll_up(rows, count, buffer.blank(), kept);
    buffer.done(scrolled);
}

pub(crate) fn scroll_down_from(buffer: &mut ScreenBuffer, first: usize, count: usize) {
    let rows = first..buffer.region.end;
    let count = count.min(buffer.region.len()).min(rows.len());
    if rows.is_empty() || count == 0 {
        return;
    }
    let scrolled = buffer.rows.scroll_down(rows, count, buffer.blank());
    buffer.done(scrolled);
}

pub(crate) fn insert_lines(buffer: &mut ScreenBuffer, count: usize) {
    let row = buffer.cursor.row;
    if buffer.region.contains(&row) {
        scroll_down_from(buffer, row, count);
    }
}
