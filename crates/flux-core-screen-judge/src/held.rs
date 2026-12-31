use std::ops::Range;

use flux_core_screen::{Kind, Look};

// What a screen is seen to hold, as plain values two screens can be
// compared by. Cells alone would pass a wrong screen: much of what a
// screen holds shows only at the next byte (the pen, a wrap owed, the
// tab stops, the region), so all of it is here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub front: SeenScreen,
    // The first screen, while the other one is in front. The other
    // one is emptied each time a program goes to it, so what it holds
    // while behind is nothing a program can see.
    pub behind: Option<SeenScreen>,
    // The rows that have left the first screen's top, oldest first.
    pub above: Vec<SeenRow>,
    pub modes: String,
    // Which of the cursor's four sets of characters is in use.
    pub charset_in_use: u8,
    // Every stop but one in the last column, which no tab can tell
    // from the row's end.
    pub tab_stops: Vec<usize>,
    pub region: Range<usize>,
    pub title: Option<String>,
    // The titles put by, the oldest first.
    pub title_stack: Vec<Option<String>>,
    // The colors a program has set, by the library's number for each.
    pub palette: Vec<(usize, [u8; 3])>,
    // `None` where no program has asked for a style.
    pub cursor_style: Option<(String, bool)>,
    pub answered: Vec<String>,
    pub bells: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeenScreen {
    pub rows: Vec<SeenRow>,
    pub cursor: SeenCursor,
    pub saved: SeenCursor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeenRow {
    pub cells: Vec<SeenCell>,
    pub wraps: bool,
}

impl SeenRow {
    #[must_use]
    pub fn text(&self) -> String {
        self.cells.iter().map(|cell| cell.character).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeenCell {
    // A cell nothing was written to holds a space.
    pub character: char,
    pub kind: Kind,
    pub look: Look,
    // Characters of no width written after it.
    pub joined: Vec<char>,
    pub link: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeenCursor {
    pub row: usize,
    pub column: usize,
    pub pen: Look,
    pub wrap_owed: bool,
    // For each of the four sets, whether it is the line-drawing one.
    pub line_drawing: [bool; 4],
}
