use alacritty_terminal::Term;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Osc52, TermMode, color};
use alacritty_terminal::vte::ansi::{
    CharsetIndex, ClearMode, Handler as _, NamedPrivateMode, PrivateMode, StandardCharset,
};
use flux_core_parser::Parser;

use crate::by_hand;
use crate::constants::{NONE_ASKED, PAST_EVERY_ROW, ROWS_KEPT};
use crate::hears::Hears;
use crate::held::{Held, SeenRow};
use crate::seen::{above, screen};
use crate::to_library::ToLibrary;

// The screen Flux uses today, fed by the core's parser: what the
// core's own screen is held to, and the time it is to beat.
pub struct Library {
    term: Term<Hears>,
    config: Config,
    hears: Hears,
    parser: Parser,
}

impl Library {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        let hears = Hears::default();
        hears.sized(columns, rows);
        // As Flux sets it: no clipboard read by the library, no Kitty
        // keyboard.
        let config = Config {
            scrolling_history: ROWS_KEPT,
            default_cursor_style: NONE_ASKED,
            osc52: Osc52::Disabled,
            kitty_keyboard: false,
            ..Config::default()
        };
        Self {
            term: Term::new(config.clone(), &TermSize::new(columns, rows), hears.clone()),
            config,
            hears,
            parser: Parser::new(),
        }
    }

    pub fn read(&mut self, bytes: &[u8]) {
        self.parser.all(bytes, &mut ToLibrary(&mut self.term));
    }

    pub fn resize(&mut self, columns: usize, rows: usize) {
        self.hears.sized(columns, rows);
        self.term.resize(TermSize::new(columns, rows));
    }

    // What Flux does to the screen with its own hands (`by_hand.rs`),
    // each as the core's own call of the same name.
    pub fn line_starts_at_the_cursor(&mut self) {
        by_hand::line_starts_at_the_cursor(&mut self.term);
    }

    pub fn put_cursor(&mut self, row: usize, column: usize) {
        by_hand::put_cursor(&mut self.term, row, column);
    }

    pub fn cursor_to_row(&mut self, row: usize) {
        by_hand::cursor_to_row(&mut self.term, row);
    }

    // The rows come down and the cursor is left on its row.
    pub fn bring_down(&mut self, rows: usize) {
        by_hand::bring_down(&mut self.term, &self.config, rows, |_| {});
    }

    // As before a shell's erase of all below its prompt: the rows
    // come down, the cursor goes to the first of them, and where any
    // came all from there down is erased, on the taller screen.
    pub fn bring_down_and_erase(&mut self, rows: usize) {
        by_hand::bring_down(&mut self.term, &self.config, rows, |taller| {
            by_hand::put_cursor(taller, 0, 0);
            if rows > 0 {
                taller.clear_screen(ClearMode::Below);
            }
        });
    }

    pub fn take_from_the_top(&mut self, of_the_screen: usize) -> Vec<SeenRow> {
        by_hand::take_from_the_top(&mut self.term, &self.config, of_the_screen)
    }

    pub fn leave_empty(&mut self) {
        by_hand::leave_empty(&mut self.term);
    }

    #[must_use]
    pub fn last_written(&self) -> usize {
        by_hand::last_written(self.term.grid())
    }

    #[must_use]
    pub fn waiting(&self) -> usize {
        self.term.grid().history_size()
    }

    // A number that differs where the front screen's characters or
    // the cursor's place do (the rows above are left out: how many
    // are kept is each screen's own): for a bench to say two screens ended the
    // same without holding either.
    #[must_use]
    pub fn sum(&self) -> u64 {
        let grid = self.term.grid();
        let rows = i32::try_from(grid.screen_lines()).unwrap_or(i32::MAX);
        let characters = (0_i32..rows).flat_map(|row| {
            (0..grid.columns()).map(move |column| grid[Line(row)][Column(column)].c)
        });
        sum_of(
            characters,
            grid.cursor.point.column.0,
            grid.cursor.point.line.0,
        )
    }

    // What the screen holds. Much of it the library shows to nobody,
    // and it is found by what the library does next: so this ends the
    // screen's use.
    #[must_use]
    pub fn held(mut self) -> Held {
        let modes = format!("{:?}", self.term.mode());
        let cursor_style = Some(self.term.cursor_style())
            .filter(|style| *style != NONE_ASKED)
            .map(|style| (format!("{:?}", style.shape), style.blinking));
        let palette = (0..color::COUNT)
            .filter_map(|index| self.term.colors()[index].map(|rgb| (index, [rgb.r, rgb.g, rgb.b])))
            .collect();
        let front = screen(self.term.grid());
        let behind = self.term.mode().contains(TermMode::ALT_SCREEN).then(|| {
            // Back to the first screen, which the library does not
            // empty on the way.
            self.term.swap_alt();
            screen(self.term.grid())
        });
        let above = above(self.term.grid());
        let heard = self.hears.heard();
        let (title, title_stack) = self.titles();
        let region = self.region();
        Held {
            front,
            behind,
            above,
            modes,
            charset_in_use: self.charset_in_use(),
            tab_stops: self.tab_stops(),
            region,
            title,
            title_stack,
            palette,
            cursor_style,
            answered: heard.answered,
            bells: heard.bells,
        }
    }

    // The library tells of a title when one is taken back off the
    // stack, and of nothing when the stack is empty.
    fn titles(&mut self) -> (Option<String>, Vec<Option<String>>) {
        self.term.push_title();
        let mut told = Vec::new();
        loop {
            self.hears.forget_titles();
            self.term.pop_title();
            match self.hears.heard().titles.pop() {
                Some(title) => told.push(title),
                None => break,
            }
        }
        let mut stack = told.split_off(1.min(told.len()));
        stack.reverse();
        (told.pop().flatten(), stack)
    }

    // With the origin at the region's top, the first row is the
    // region's first and a row past every row is its last.
    fn region(&mut self) -> std::ops::Range<usize> {
        let origin = PrivateMode::Named(NamedPrivateMode::Origin);
        self.term.set_private_mode(origin);
        self.term.goto(0, 0);
        let top = self.row();
        self.term.goto(PAST_EVERY_ROW, 0);
        let last = self.row();
        self.term.unset_private_mode(origin);
        top..last + 1
    }

    // A tab backward stops at each stop in turn, and stays where it
    // is when there is none before it.
    fn tab_stops(&mut self) -> Vec<usize> {
        self.term.goto(0, usize::MAX);
        let mut stops = Vec::new();
        loop {
            let before = self.column();
            self.term.move_backward_tabs(1);
            if self.column() == before {
                break;
            }
            stops.push(self.column());
        }
        stops.reverse();
        stops
    }

    // Two characters written, each with the four sets laid out so
    // that one bit of the set's number says which was used.
    fn charset_in_use(&mut self) -> u8 {
        let slots = [
            CharsetIndex::G0,
            CharsetIndex::G1,
            CharsetIndex::G2,
            CharsetIndex::G3,
        ];
        let mut number = 0;
        for (bit, drawing) in [
            (1, [false, true, false, true]),
            (2, [false, false, true, true]),
        ] {
            for (slot, draws) in slots.into_iter().zip(drawing) {
                let charset = if draws {
                    StandardCharset::SpecialCharacterAndLineDrawing
                } else {
                    StandardCharset::Ascii
                };
                self.term.configure_charset(slot, charset);
            }
            self.term.goto(0, 0);
            self.term.input(PROBE);
            if self.term.grid()[Line(0)][Column(0)].c != PROBE {
                number += bit;
            }
        }
        number
    }

    fn row(&self) -> usize {
        usize::try_from(self.term.grid().cursor.point.line.0).unwrap_or(usize::MAX)
    }

    fn column(&self) -> usize {
        self.term.grid().cursor.point.column.0
    }
}

// A letter the line-drawing set draws as something else.
const PROBE: char = 'q';

pub(crate) fn sum_of(characters: impl Iterator<Item = char>, column: usize, row: i32) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::hash::DefaultHasher::new();
    for character in characters {
        character.hash(&mut hasher);
    }
    (column, row).hash(&mut hasher);
    hasher.finish()
}

impl std::fmt::Debug for Library {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Library")
            .field("columns", &self.term.columns())
            .field("rows", &self.term.screen_lines())
            .finish_non_exhaustive()
    }
}
