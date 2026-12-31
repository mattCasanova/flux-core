use crate::constants::{
    BLUE_SHIFT, GREEN_SHIFT, PAINT_BITS, PAINT_INDEXED, PAINT_NAMED, PAINT_RGB, PAINT_TAG_SHIFT,
    PAINT_VALUE_BITS,
};

// A color a program can ask a cell to have. `Default` is whatever the
// field it sits in takes when nothing was asked: the foreground's,
// the background's, or no color of the underline's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Paint {
    #[default]
    Default,
    // One of the names a program can ask for, by its number: black is
    // nought.
    Named(u8),
    Indexed(u8),
    Rgb {
        red: u8,
        green: u8,
        blue: u8,
    },
}

pub(crate) const fn low_bits(bits: u32) -> u64 {
    (1 << bits) - 1
}

impl Paint {
    pub(crate) const fn packed(self) -> u64 {
        match self {
            Self::Default => 0,
            // A wider number than a byte, so that the last name's
            // number and one still fits.
            Self::Named(name) => (PAINT_NAMED << PAINT_TAG_SHIFT) | (wide(name) + 1),
            Self::Indexed(index) => (PAINT_INDEXED << PAINT_TAG_SHIFT) | wide(index),
            Self::Rgb { red, green, blue } => {
                (PAINT_RGB << PAINT_TAG_SHIFT)
                    | wide(red)
                    | (wide(green) << GREEN_SHIFT)
                    | (wide(blue) << BLUE_SHIFT)
            }
        }
    }

    // Any 26 bits give a color: a tag nothing packs reads as the
    // default, and so does a name's number past a byte.
    pub(crate) const fn unpacked(bits: u64) -> Self {
        let bits = bits & low_bits(PAINT_BITS);
        let value = bits & low_bits(PAINT_VALUE_BITS);
        let [first, second, third, over, ..] = value.to_le_bytes();
        match bits >> PAINT_TAG_SHIFT {
            PAINT_NAMED => {
                let number = u16::from_le_bytes([first, second]);
                match (number.wrapping_sub(1).to_le_bytes(), third, over) {
                    ([name, 0], 0, 0) => Self::Named(name),
                    _ => Self::Default,
                }
            }
            PAINT_INDEXED => Self::Indexed(first),
            PAINT_RGB => Self::Rgb {
                red: first,
                green: second,
                blue: third,
            },
            _ => Self::Default,
        }
    }
}

const fn wide(byte: u8) -> u64 {
    u64::from_le_bytes([byte, 0, 0, 0, 0, 0, 0, 0])
}
