use std::fmt::{Debug, Write};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Call {
    Character(char),
    Named { name: &'static str, with: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub calls: Vec<Call>,
}

impl Written {
    pub(crate) fn character(&mut self, character: char) {
        self.calls.push(Call::Character(character));
    }

    pub(crate) fn named(&mut self, name: &'static str, said: &[&dyn Debug]) {
        let mut with = String::new();
        for one in said {
            // Writing to a `String` cannot fail.
            if write!(with, "{one:?};").is_err() {
                with.push('?');
            }
        }
        self.calls.push(Call::Named { name, with });
    }
}

// What a bench checks its answer by, at no cost worth timing: a flood
// is too long to write every call down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub characters: u64,
    pub calls: u64,
}
