use flux_core_screenbuffer::{Kind, Look, Marks, Paint, Takes, Underline};

use crate::held::{SeenCell, SeenRow};

// A line as Flux makes one today from the library's rows, written
// down a cell at a time with nothing done for speed: what the core's
// own way of making a line is held to. The rules are those of
// Flux's `rows.rs` (a row's cells) and its `line.rs` (a line's rows).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeenLine {
    pub text: String,
    // Each character's look and what it takes, joined where two side
    // by side are alike.
    pub runs: Vec<(usize, Look, Takes)>,
    pub cells: usize,
    pub ended: bool,
}

// The lines a list of rows makes, oldest first. The last is not
// ended where its last row wraps.
#[must_use]
pub fn lines_of(rows: &[SeenRow]) -> Vec<SeenLine> {
    let mut lines: Vec<SeenLine> = Vec::new();
    for row in rows {
        if lines.last().is_none_or(|line| line.ended) {
            lines.push(SeenLine::default());
        }
        if let Some(line) = lines.last_mut() {
            take(line, row);
        }
    }
    lines
}

pub(crate) fn is_blank(cell: &SeenCell) -> bool {
    matches!(cell.character, ' ' | '\t')
        && cell.look.background == Paint::Default
        && !cell.look.marks.has(Marks::INVERSE)
        && !cell.look.marks.has(Marks::STRUCK)
        && cell.look.underline == Underline::None
}

fn take(line: &mut SeenLine, row: &SeenRow) {
    let mut cells: Vec<&SeenCell> = row.cells.iter().collect();
    let mut to_the_edge = true;
    if row.wraps {
        if cells
            .last()
            .is_some_and(|last| last.kind == Kind::EdgeSpare)
        {
            cells.pop();
            to_the_edge = false;
        }
    } else {
        while cells.last().is_some_and(|last| is_blank(last)) {
            cells.pop();
        }
        // The spare half of a wide character stays with it.
        let next = row.cells.get(cells.len());
        if cells.last().is_some_and(|last| last.kind == Kind::Wide)
            && let Some(spare) = next.filter(|next| next.kind == Kind::WideSpare)
        {
            cells.push(spare);
        }
    }
    let mut at = 0;
    while let Some(cell) = cells.get(at) {
        let spare_follows = cells
            .get(at + 1)
            .is_some_and(|next| next.kind == Kind::WideSpare);
        let takes = match cell.kind {
            Kind::Wide if spare_follows => Takes::TwoCells,
            Kind::Wide if at + 1 == cells.len() && to_the_edge && at != 0 => Takes::TheLastOfItsRow,
            Kind::Wide => Takes::OneOfItsTwo,
            Kind::Ordinary | Kind::WideSpare | Kind::EdgeSpare => Takes::OneCell,
        };
        line.text.push(if cell.character == '\t' {
            ' '
        } else {
            cell.character
        });
        match line.runs.last_mut() {
            Some((characters, look, took)) if *look == cell.look && *took == takes => {
                *characters += 1;
            }
            _ => line.runs.push((1, cell.look, takes)),
        }
        line.cells += takes.cells();
        at += takes.cells();
    }
    line.ended = !row.wraps;
}
