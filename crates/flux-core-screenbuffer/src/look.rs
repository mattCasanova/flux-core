use crate::constants::{BOLD, DIM, EVERY_MARK, HIDDEN, INVERSE, ITALIC, STRUCK};
use crate::paint::Paint;

// The marks a cell can carry beside its colors, each on or off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Marks(u8);

impl Marks {
    pub const NONE: Self = Self(0);
    pub const BOLD: Self = Self(BOLD);
    pub const ITALIC: Self = Self(ITALIC);
    pub const DIM: Self = Self(DIM);
    pub const INVERSE: Self = Self(INVERSE);
    pub const HIDDEN: Self = Self(HIDDEN);
    pub const STRUCK: Self = Self(STRUCK);

    #[must_use]
    pub const fn with(self, marks: Self) -> Self {
        Self(self.0 | marks.0)
    }

    #[must_use]
    pub const fn without(self, marks: Self) -> Self {
        Self(self.0 & !marks.0)
    }

    #[must_use]
    pub const fn has(self, marks: Self) -> bool {
        self.0 & marks.0 == marks.0
    }

    pub(crate) const fn bits(self) -> u8 {
        self.0
    }

    pub(crate) const fn of(bits: u8) -> Self {
        Self(bits & EVERY_MARK)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Underline {
    #[default]
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

impl Underline {
    pub(crate) const fn packed(self) -> u64 {
        match self {
            Self::None => 0,
            Self::Single => 1,
            Self::Double => 2,
            Self::Curly => 3,
            Self::Dotted => 4,
            Self::Dashed => 5,
        }
    }

    // A number nothing packs reads as no underline.
    pub(crate) const fn unpacked(bits: u64) -> Self {
        match bits {
            1 => Self::Single,
            2 => Self::Double,
            3 => Self::Curly,
            4 => Self::Dotted,
            5 => Self::Dashed,
            _ => Self::None,
        }
    }
}

// How a cell looks: its colors and its marks. It is a type apart from
// the cell's packing, so that a frame, a line and an answer are handed
// looks, and the packing can change with nothing else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Look {
    pub foreground: Paint,
    pub background: Paint,
    pub marks: Marks,
    pub underline: Underline,
    // `Paint::Default` is no color of the underline's own.
    pub underline_color: Paint,
}
