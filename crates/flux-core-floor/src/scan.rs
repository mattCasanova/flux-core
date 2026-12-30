use crate::constants::{
    BEGINS_A_CSI, BEGINS_AN_OSC, BELL, CARRIAGE_RETURN, DELETE, ESCAPE, FIRST_BEYOND_ASCII,
    FIRST_DIGIT, FIRST_THAT_ENDS_A_CSI, LAST_DIGIT, LAST_THAT_ENDS_A_CSI, LINE_FEED, PARTS_NUMBERS,
    TEN,
};
use crate::runs::Way;

// What a scan counted. It is all a scan makes: there is no screen.
// The counts are what holds the compiler to doing the work, and what
// a test compares with `vte`'s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub text: usize,
    pub line_feeds: usize,
    pub carriage_returns: usize,
    pub other_controls: usize,
    pub beyond_ascii: usize,
    pub sequences: usize,
    pub numbers: usize,
    pub strings: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Within {
    #[default]
    Text,
    Escape,
    Csi {
        number: usize,
    },
    Osc,
    OscAtAnEscape,
}

// The least a parser does: it finds each run of text, each control
// and each sequence with its numbers, and is cut anywhere by a read.
// Text past ASCII is counted and not decoded.
#[derive(Clone, Copy, Debug)]
pub struct Scan {
    way: Way,
    within: Within,
    found: Found,
}

impl Scan {
    #[must_use]
    pub fn new(way: Way) -> Self {
        Self {
            way,
            within: Within::default(),
            found: Found::default(),
        }
    }

    #[must_use]
    pub const fn found(&self) -> Found {
        self.found
    }

    pub fn read(&mut self, bytes: &[u8]) {
        let mut unread = bytes;
        while let Some((first, rest)) = unread.split_first() {
            unread = match self.within {
                Within::Text => self.text(unread),
                Within::Escape => {
                    self.after_an_escape(*first);
                    rest
                }
                Within::Csi { number } => {
                    self.in_a_csi(number, *first);
                    rest
                }
                Within::Osc => self.in_an_osc(unread),
                Within::OscAtAnEscape => {
                    self.found.strings += 1;
                    self.within = Within::Text;
                    rest
                }
            };
        }
    }

    fn text<'bytes>(&mut self, bytes: &'bytes [u8]) -> &'bytes [u8] {
        let (text, after) = bytes.split_at(self.way.text(bytes));
        self.found.text += text.len();
        let Some((ends, rest)) = after.split_first() else {
            return after;
        };
        match *ends {
            ESCAPE => self.within = Within::Escape,
            LINE_FEED => self.found.line_feeds += 1,
            CARRIAGE_RETURN => self.found.carriage_returns += 1,
            FIRST_BEYOND_ASCII.. => self.found.beyond_ascii += 1,
            // `vte` passes a delete by and tells nobody.
            DELETE => {}
            _ => self.found.other_controls += 1,
        }
        rest
    }

    const fn after_an_escape(&mut self, byte: u8) {
        self.within = match byte {
            BEGINS_A_CSI => Within::Csi { number: 0 },
            BEGINS_AN_OSC => Within::Osc,
            _ => {
                self.found.sequences += 1;
                Within::Text
            }
        };
    }

    fn in_a_csi(&mut self, number: usize, byte: u8) {
        self.within = match byte {
            FIRST_DIGIT..=LAST_DIGIT => Within::Csi {
                number: number
                    .wrapping_mul(TEN)
                    .wrapping_add(usize::from(byte - FIRST_DIGIT)),
            },
            PARTS_NUMBERS => {
                self.found.numbers = self.found.numbers.wrapping_add(number);
                Within::Csi { number: 0 }
            }
            FIRST_THAT_ENDS_A_CSI..=LAST_THAT_ENDS_A_CSI => {
                self.found.numbers = self.found.numbers.wrapping_add(number);
                self.found.sequences += 1;
                Within::Text
            }
            _ => Within::Csi { number },
        };
    }

    // An OSC is rare, and how its end is found is no part of what is
    // compared.
    fn in_an_osc<'bytes>(&mut self, bytes: &'bytes [u8]) -> &'bytes [u8] {
        let Some(ends) = memchr::memchr2(BELL, ESCAPE, bytes) else {
            return &[];
        };
        let (_, after) = bytes.split_at(ends);
        let Some((ender, rest)) = after.split_first() else {
            return after;
        };
        if *ender == BELL {
            self.found.strings += 1;
            self.within = Within::Text;
        } else {
            self.within = Within::OscAtAnEscape;
        }
        rest
    }
}
