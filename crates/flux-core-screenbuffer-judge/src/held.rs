use std::ops::Range;

use flux_core_screenbuffer::{Kind, Look};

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

impl Held {
    // The same, less what the core leaves out on purpose (the listed
    // differences): the marks that join a character, which Flux drops
    // when it reads a row, and a link, which Flux drops too.
    #[must_use]
    pub fn less_what_the_core_leaves_out(mut self) -> Self {
        let screens = [Some(&mut self.front), self.behind.as_mut()];
        let rows = screens
            .into_iter()
            .flatten()
            .flat_map(|screen| screen.rows.iter_mut())
            .chain(self.above.iter_mut());
        for cell in rows.flat_map(|row| row.cells.iter_mut()) {
            cell.joined.clear();
            cell.link = None;
        }
        self
    }

    // Where two differ, each in a line: the whole of two screens is
    // too much to read.
    #[must_use]
    pub fn differences(&self, other: &Self) -> Vec<String> {
        let mut found = Vec::new();
        let mut say = |what: &str, ours: &dyn std::fmt::Debug, theirs: &dyn std::fmt::Debug| {
            found.push(format!("{what}: {ours:?} against {theirs:?}"));
        };
        rows_differ("front", &self.front.rows, &other.front.rows, &mut say);
        rows_differ("above", &self.above, &other.above, &mut say);
        if self.front.cursor != other.front.cursor {
            say("cursor", &self.front.cursor, &other.front.cursor);
        }
        if self.front.saved != other.front.saved {
            say("saved cursor", &self.front.saved, &other.front.saved);
        }
        if self.behind != other.behind {
            say("the screen behind", &"one", &"another");
        }
        let (ours, theirs) = (self.rest(), other.rest());
        if ours != theirs {
            say("the rest", &ours, &theirs);
        }
        found
    }

    fn rest(&self) -> impl PartialEq + std::fmt::Debug + '_ {
        (
            &self.modes,
            self.charset_in_use,
            &self.tab_stops,
            &self.region,
            (&self.title, &self.title_stack),
            &self.palette,
            &self.cursor_style,
            &self.answered,
            self.bells,
        )
    }
}

fn rows_differ(
    which: &str,
    ours: &[SeenRow],
    theirs: &[SeenRow],
    say: &mut impl FnMut(&str, &dyn std::fmt::Debug, &dyn std::fmt::Debug),
) {
    if ours.len() != theirs.len() {
        say(&format!("{which}: rows"), &ours.len(), &theirs.len());
    }
    for (row, (our, their)) in ours.iter().zip(theirs).enumerate() {
        if our.wraps != their.wraps {
            say(
                &format!("{which} row {row} wraps"),
                &our.wraps,
                &their.wraps,
            );
        }
        let cells = our.cells.iter().zip(&their.cells).enumerate();
        if let Some((column, (cell, other))) =
            cells.into_iter().find(|(_, (cell, other))| cell != other)
        {
            say(&format!("{which} row {row} column {column}"), cell, other);
        }
    }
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
