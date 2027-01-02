use crate::constants::{
    BACKGROUND_SHIFT, CHARACTER_BITS, FOREGROUND_SHIFT, JOINED_SHIFT, KIND_BITS, KIND_SHIFT,
    MARKS_BITS, MARKS_SHIFT, PAINT_BITS, SHOWS_ON_A_SPACE, SPACE, TAB, UNDERLINE_BITS,
    UNDERLINE_COLOR_SHIFT, UNDERLINE_SHIFT, WRAPS_SHIFT,
};
use crate::look::{Look, Marks, Underline};
use crate::paint::{Paint, low_bits};

// How a cell's character takes cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    #[default]
    Ordinary,
    // The first of the two cells a wide character takes.
    Wide,
    // The second of them, which holds no character of its own.
    WideSpare,
    // The last cell of a row, left empty because a wide character
    // did not fit in it and went to the next row.
    EdgeSpare,
}

impl Kind {
    const fn packed(self) -> u64 {
        match self {
            Self::Ordinary => 0,
            Self::Wide => 1,
            Self::WideSpare => 2,
            Self::EdgeSpare => 3,
        }
    }

    const fn unpacked(bits: u64) -> Self {
        match bits {
            1 => Self::Wide,
            2 => Self::WideSpare,
            3 => Self::EdgeSpare,
            _ => Self::Ordinary,
        }
    }
}

// One place on the screen: a character and how it looks, in sixteen
// bytes with the colors inside. All zeros is the empty cell: no
// character, the default look. A row of them is emptied by zeroing
// it, and a row never written needs nothing done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cell {
    first: u64,
    second: u64,
}

impl Cell {
    pub const EMPTY: Self = Self {
        first: 0,
        second: 0,
    };

    // The bits of the first word that are how a cell looks. All of
    // the second are.
    pub(crate) const LOOKS: u64 = (low_bits(PAINT_BITS) << FOREGROUND_SHIFT)
        | (low_bits(MARKS_BITS) << MARKS_SHIFT)
        | (low_bits(UNDERLINE_BITS) << UNDERLINE_SHIFT);

    #[must_use]
    pub fn new(character: char, kind: Kind, look: Look) -> Self {
        Self::EMPTY.with(character, kind).looking(look)
    }

    // A cell that holds no character and has this look: what an erase
    // leaves under a pen with a background.
    #[must_use]
    pub const fn blank(look: Look) -> Self {
        Self::EMPTY.looking(look)
    }

    fn with(self, character: char, kind: Kind) -> Self {
        // A `char` is at most 21 bits, by what a `char` is.
        let character = wide(u32::from(character));
        Self {
            first: self.first | character | (kind.packed() << KIND_SHIFT),
            second: self.second,
        }
    }

    const fn looking(self, look: Look) -> Self {
        Self {
            first: self.first
                | (look.foreground.packed() << FOREGROUND_SHIFT)
                | (wide_byte(look.marks.bits()) << MARKS_SHIFT)
                | (look.underline.packed() << UNDERLINE_SHIFT),
            second: self.second
                | (look.background.packed() << BACKGROUND_SHIFT)
                | (look.underline_color.packed() << UNDERLINE_COLOR_SHIFT),
        }
    }

    // The same cell, with a mark of no width written onto it, or
    // with none.
    #[must_use]
    pub const fn joined_to(self, joined: bool) -> Self {
        let bit = 1 << JOINED_SHIFT;
        Self {
            first: if joined {
                self.first | bit
            } else {
                self.first & !bit
            },
            second: self.second,
        }
    }

    #[must_use]
    pub const fn is_joined_to(self) -> bool {
        self.first & (1 << JOINED_SHIFT) != 0
    }

    // The same cell, marked as the place its line goes on to the
    // next row from, or not.
    #[must_use]
    pub const fn wrapping(self, wraps: bool) -> Self {
        let bit = 1 << WRAPS_SHIFT;
        Self {
            first: if wraps {
                self.first | bit
            } else {
                self.first & !bit
            },
            second: self.second,
        }
    }

    #[must_use]
    pub const fn wraps(self) -> bool {
        self.first & (1 << WRAPS_SHIFT) != 0
    }

    // Nought for an ordinary cell. A run of cells is ordinary where
    // these, joined by `or`, are nought: the check made before a run
    // is written over them, with no branch for each cell.
    pub(crate) const fn kind_bits(self) -> u64 {
        self.first & (low_bits(KIND_BITS) << KIND_SHIFT)
    }

    // The same cell, with another foreground.
    #[must_use]
    pub const fn with_foreground(self, paint: Paint) -> Self {
        Self {
            first: (self.first & !(low_bits(PAINT_BITS) << FOREGROUND_SHIFT))
                | (paint.packed() << FOREGROUND_SHIFT),
            second: self.second,
        }
    }

    #[must_use]
    pub const fn with_background(self, paint: Paint) -> Self {
        Self {
            first: self.first,
            second: (self.second & !(low_bits(PAINT_BITS) << BACKGROUND_SHIFT))
                | (paint.packed() << BACKGROUND_SHIFT),
        }
    }

    #[must_use]
    pub const fn with_underline_color(self, paint: Paint) -> Self {
        Self {
            first: self.first,
            second: (self.second & !(low_bits(PAINT_BITS) << UNDERLINE_COLOR_SHIFT))
                | (paint.packed() << UNDERLINE_COLOR_SHIFT),
        }
    }

    #[must_use]
    pub const fn with_underline(self, underline: Underline) -> Self {
        Self {
            first: (self.first & !(low_bits(UNDERLINE_BITS) << UNDERLINE_SHIFT))
                | (underline.packed() << UNDERLINE_SHIFT),
            second: self.second,
        }
    }

    // The same cell, with these marks more.
    #[must_use]
    pub const fn marked(self, marks: Marks) -> Self {
        Self {
            first: self.first | (wide_byte(marks.bits()) << MARKS_SHIFT),
            second: self.second,
        }
    }

    // The same cell, without these marks.
    #[must_use]
    pub const fn unmarked(self, marks: Marks) -> Self {
        Self {
            first: self.first & !(wide_byte(marks.bits()) << MARKS_SHIFT),
            second: self.second,
        }
    }

    // A cell that holds nothing, in this cell's background: what an
    // erase leaves.
    #[must_use]
    pub const fn background_alone(self) -> Self {
        Self {
            first: 0,
            second: self.second & (low_bits(PAINT_BITS) << BACKGROUND_SHIFT),
        }
    }

    // Whether it shows nothing: a space, or a tab's cell, in the
    // default background, with no mark that shows on a space and no
    // underline. A space's foreground, and that it is bold, show
    // nothing. The room at a row's end is cells like these.
    #[must_use]
    pub const fn is_blank(self) -> bool {
        let character = self.first & low_bits(CHARACTER_BITS);
        let shows = (wide_byte(SHOWS_ON_A_SPACE) << MARKS_SHIFT)
            | (low_bits(UNDERLINE_BITS) << UNDERLINE_SHIFT);
        (character == 0 || character == SPACE || character == TAB)
            && self.first & shows == 0
            && self.second & (low_bits(PAINT_BITS) << BACKGROUND_SHIFT) == 0
    }

    // Whether two cells look alike, whatever they hold.
    #[must_use]
    pub const fn looks_like(self, other: Self) -> bool {
        (self.first ^ other.first) & Self::LOOKS == 0 && self.second == other.second
    }

    // The two words, for what reads many cells at a step (`told.rs`).
    pub(crate) const fn words(self) -> (u64, u64) {
        (self.first, self.second)
    }

    // The same cell, of another kind.
    #[must_use]
    pub const fn of_kind(self, kind: Kind) -> Self {
        Self {
            first: (self.first & !(low_bits(KIND_BITS) << KIND_SHIFT))
                | (kind.packed() << KIND_SHIFT),
            second: self.second,
        }
    }

    // The same cell, holding a character of ASCII: a run of them is
    // written by this alone.
    #[must_use]
    pub const fn lettered_ascii(self, byte: u8) -> Self {
        Self {
            first: (self.first & !low_bits(CHARACTER_BITS)) | wide_byte(byte),
            second: self.second,
        }
    }

    // The same cell, holding another character.
    #[must_use]
    pub fn lettered(self, character: char) -> Self {
        Self {
            first: (self.first & !low_bits(CHARACTER_BITS)) | wide(u32::from(character)),
            second: self.second,
        }
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.first == 0 && self.second == 0
    }

    // None where the cell holds no character: it reads as a blank.
    #[must_use]
    pub const fn character(self) -> Option<char> {
        let [first, second, third, fourth, ..] =
            (self.first & low_bits(CHARACTER_BITS)).to_le_bytes();
        match u32::from_le_bytes([first, second, third, fourth]) {
            0 => None,
            bits => char::from_u32(bits),
        }
    }

    #[must_use]
    pub const fn kind(self) -> Kind {
        Kind::unpacked((self.first >> KIND_SHIFT) & low_bits(KIND_BITS))
    }

    #[must_use]
    pub const fn look(self) -> Look {
        let [marks, ..] = ((self.first >> MARKS_SHIFT) & low_bits(MARKS_BITS)).to_le_bytes();
        Look {
            foreground: Paint::unpacked(self.first >> FOREGROUND_SHIFT),
            background: Paint::unpacked(self.second >> BACKGROUND_SHIFT),
            marks: Marks::of(marks),
            underline: Underline::unpacked(
                (self.first >> UNDERLINE_SHIFT) & low_bits(UNDERLINE_BITS),
            ),
            underline_color: Paint::unpacked(
                (self.second >> UNDERLINE_COLOR_SHIFT) & low_bits(PAINT_BITS),
            ),
        }
    }
}

const fn wide(number: u32) -> u64 {
    let [first, second, third, fourth] = number.to_le_bytes();
    u64::from_le_bytes([first, second, third, fourth, 0, 0, 0, 0])
}

const fn wide_byte(byte: u8) -> u64 {
    u64::from_le_bytes([byte, 0, 0, 0, 0, 0, 0, 0])
}
