use std::cell::RefCell;
use std::rc::Rc;

use alacritty_terminal::event::{Event, EventListener, WindowSize};

use crate::constants::{CELL_HEIGHT, CELL_WIDTH, COLOR_ANSWERED};

// What the library says as it works, kept in the order it was said.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Heard {
    pub(crate) answered: Vec<String>,
    // Each title the library told of: `None` is "back to the first".
    pub(crate) titles: Vec<Option<String>>,
    pub(crate) bells: usize,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Hears {
    heard: Rc<RefCell<Heard>>,
    size: Rc<RefCell<(u16, u16)>>,
}

impl Hears {
    pub(crate) fn sized(&self, columns: usize, rows: usize) {
        *self.size.borrow_mut() = (
            u16::try_from(columns).unwrap_or(u16::MAX),
            u16::try_from(rows).unwrap_or(u16::MAX),
        );
    }

    pub(crate) fn heard(&self) -> Heard {
        self.heard.borrow().clone()
    }

    pub(crate) fn forget_titles(&self) {
        self.heard.borrow_mut().titles.clear();
    }
}

impl EventListener for Hears {
    fn send_event(&self, event: Event) {
        let mut heard = self.heard.borrow_mut();
        match event {
            Event::PtyWrite(text) => heard.answered.push(text),
            Event::ColorRequest(index, answer) => {
                heard
                    .answered
                    .push(format!("color {index}: {}", answer(COLOR_ANSWERED)));
            }
            Event::TextAreaSizeRequest(answer) => {
                let (num_cols, num_lines) = *self.size.borrow();
                heard.answered.push(answer(WindowSize {
                    num_lines,
                    num_cols,
                    cell_width: CELL_WIDTH,
                    cell_height: CELL_HEIGHT,
                }));
            }
            Event::ClipboardStore(_, text) => heard.answered.push(format!("clipboard: {text}")),
            Event::ClipboardLoad(_, answer) => heard.answered.push(answer("")),
            Event::Title(title) => heard.titles.push(Some(title)),
            Event::ResetTitle => heard.titles.push(None),
            Event::Bell => heard.bells += 1,
            Event::MouseCursorDirty
            | Event::CursorBlinkingChange
            | Event::Wakeup
            | Event::Exit
            | Event::ChildExit(_) => {}
        }
    }
}
