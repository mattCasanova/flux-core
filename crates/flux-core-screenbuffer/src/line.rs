use crate::cell::{Cell, Kind};
use crate::constants::{BLANK_WRITTEN, TAB_WRITTEN};
use crate::look::Look;

// How much of a row each character of a run takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Takes {
    OneCell,
    // A wide character and its spare half.
    TwoCells,
    // A wide character whose spare half is gone: it holds one cell,
    // and still needs two columns where its line is laid out again.
    OneOfItsTwo,
    // The same, cut off by the row's end: there it needs one.
    TheLastOfItsRow,
}

impl Takes {
    #[must_use]
    pub const fn cells(self) -> usize {
        match self {
            Self::OneCell | Self::OneOfItsTwo | Self::TheLastOfItsRow => 1,
            Self::TwoCells => 2,
        }
    }
}

// So many characters of a line, side by side, that look alike and
// each take as much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub characters: usize,
    pub look: Look,
    pub takes: Takes,
}

// A line of what a program wrote, made late from the cells of the
// rows it lay in: its text, and how each stretch of it looked. Made
// when a line leaves the buffer for good, and not before: a row is
// cells for as long as a program may still write to it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    text: String,
    runs: Vec<Run>,
    cells: usize,
    ended: bool,
}

impl Line {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub fn runs(&self) -> &[Run] {
        &self.runs
    }

    // How many cells its characters took in all.
    #[must_use]
    pub const fn cells(&self) -> usize {
        self.cells
    }

    // Whether a row that did not wrap has been taken: the line is
    // whole.
    #[must_use]
    pub const fn has_ended(&self) -> bool {
        self.ended
    }

    // The text and the runs, handed over and not copied.
    #[must_use]
    pub fn into_parts(self) -> (String, Vec<Run>) {
        (self.text, self.runs)
    }

    // The next row of the line, as the buffer holds it. A row that
    // does not wrap is the line's last: the room at its end is no
    // part of the line. A row that wraps is taken whole, but for the
    // spare cell a wide character left at its edge, which is there
    // at this width alone.
    pub fn take(&mut self, row: &[Cell]) {
        let wraps = row.last().is_some_and(|last| last.wraps());
        let whole = if wraps { row } else { written(row) };
        // The spare cell a wide character left at the edge of a row
        // that wraps is no part of the line.
        let (mut left, to_the_edge) = match whole.split_last() {
            Some((last, before)) if wraps && last.kind() == Kind::EdgeSpare => (before, false),
            _ => (whole, true),
        };
        let mut first = true;
        while let Some(cell) = left.first().copied() {
            let (alike, takes) = match cell.kind() {
                Kind::Wide if is_whole(left) => (1, Takes::TwoCells),
                // One in the row's first column has room beside it.
                Kind::Wide if left.len() == 1 && to_the_edge && !first => {
                    (1, Takes::TheLastOfItsRow)
                }
                Kind::Wide => (1, Takes::OneOfItsTwo),
                // A spare half with no first half is the blank it
                // holds: the cells after it keep their columns.
                Kind::Ordinary | Kind::WideSpare | Kind::EdgeSpare => {
                    let alike = left
                        .iter()
                        .take_while(|one| one.kind() != Kind::Wide && one.looks_like(cell))
                        .count();
                    (alike, Takes::OneCell)
                }
            };
            first = false;
            let (now, _) = left.split_at_checked(alike).unwrap_or((left, &[]));
            self.text.extend(now.iter().map(|one| drawn(*one)));
            self.run(now.len(), takes, cell.look());
            left = left.get(alike * takes.cells()..).unwrap_or_default();
        }
        self.ended = !wraps;
    }

    fn run(&mut self, characters: usize, takes: Takes, look: Look) {
        match self.runs.last_mut() {
            Some(run) if run.takes == takes && run.look == look => run.characters += characters,
            _ => self.runs.push(Run {
                characters,
                look,
                takes,
            }),
        }
        self.cells += takes.cells() * characters;
    }
}

// A tab's cell, and one nothing was written to, read as a blank.
const fn drawn(cell: Cell) -> char {
    match cell.character() {
        None | Some(TAB_WRITTEN) => BLANK_WRITTEN,
        Some(character) => character,
    }
}

fn is_whole(cells: &[Cell]) -> bool {
    matches!(cells, [first, second, ..] if first.kind() == Kind::Wide && second.kind() == Kind::WideSpare)
}

// A row without the room at its end. The spare half of a wide
// character is kept with it though it is blank: it is half of what
// the program wrote.
fn written(row: &[Cell]) -> &[Cell] {
    let written = row
        .iter()
        .rposition(|cell| !cell.is_blank())
        .map_or(0, |last| last + 1);
    let ends_whole = written
        .checked_sub(1)
        .and_then(|last| row.get(last..))
        .is_some_and(is_whole);
    row.get(..written + usize::from(ends_whole)).unwrap_or(row)
}
