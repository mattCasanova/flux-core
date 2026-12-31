use crate::cell::{Cell, Kind};
use crate::controls::line_feed;
use crate::screen::Screen;
use crate::width::{Width, width};

// A character written the plain way, one at a time. It alone knows a
// wrap, a wide character and the set a character is drawn from; any
// quicker way of writing is held to it.
pub(crate) fn write(screen: &mut Screen, character: char) {
    let wide = match width(character) {
        // A mark that joins the character before it is not kept:
        // the library keeps it on the cell and Flux drops it.
        Width::None | Width::Nought => return,
        Width::One => false,
        Width::Two => true,
    };
    if screen.cursor.wrap_owed {
        wrap(screen);
    }
    if wide {
        if screen.cursor.column + 1 >= screen.rows.columns() {
            if !screen.wraps_lines {
                screen.cursor.wrap_owed = true;
                return;
            }
            // It does not fit: the last column is left marked,
            // and the character goes to the next row.
            store(screen, ' ', Kind::EdgeSpare);
            wrap(screen);
        }
        store(screen, character, Kind::Wide);
        screen.cursor.column += 1;
        store(screen, ' ', Kind::WideSpare);
    } else {
        store(screen, character, Kind::Ordinary);
    }
    if screen.cursor.column < screen.last_column() {
        screen.cursor.column += 1;
    } else {
        screen.cursor.wrap_owed = true;
    }
}

pub(crate) fn wrap(screen: &mut Screen) {
    if !screen.wraps_lines {
        return;
    }
    let wrapped = screen.rows.set_wraps(screen.cursor.row, true);
    screen.done(wrapped);
    if screen.cursor.row + 1 >= screen.region.end {
        line_feed(screen);
    } else {
        screen.cursor.row += 1;
    }
    screen.cursor.column = 0;
    screen.cursor.wrap_owed = false;
}

// One cell stored at the cursor, in the pen's look. A wide
// character it lands on, or on the spare half of, is undone
// first.
fn store(screen: &mut Screen, character: char, kind: Kind) {
    let (row, column) = (screen.cursor.row, screen.cursor.column);
    let under = screen.under_the_cursor();
    if matches!(under.kind(), Kind::Wide | Kind::WideSpare) {
        undo_the_wide_one(screen, under.kind());
    }
    if column == screen.last_column() {
        let unwrapped = screen.rows.set_wraps(row, false);
        screen.done(unwrapped);
    }
    let cell = Cell::new(screen.drawn(character), kind, screen.cursor.pen);
    let stored = screen.rows.put(row, column, cell);
    screen.done(stored);
}

fn undo_the_wide_one(screen: &mut Screen, under: Kind) {
    let (row, column) = (screen.cursor.row, screen.cursor.column);
    if under == Kind::Wide && column < screen.last_column() {
        if let Some(spare) = screen.rows.cell(row, column + 1)
            && spare.kind() == Kind::WideSpare
        {
            let stored = screen
                .rows
                .put(row, column + 1, spare.of_kind(Kind::Ordinary));
            screen.done(stored);
        }
    } else if let Some(before) = column.checked_sub(1)
        && let Some(first) = screen.rows.cell(row, before)
    {
        let kind = match first.kind() {
            Kind::Wide => Kind::Ordinary,
            other => other,
        };
        let stored = screen
            .rows
            .put(row, before, first.lettered(' ').of_kind(kind));
        screen.done(stored);
    } else {
        // A spare half in the first column has no first half.
    }
    if column <= 1
        && let Some(edge) = screen.rows.edge_before(row)
        && edge.kind() == Kind::EdgeSpare
    {
        let stored = screen
            .rows
            .put_edge_before(row, edge.of_kind(Kind::Ordinary));
        screen.done(stored);
    }
}
