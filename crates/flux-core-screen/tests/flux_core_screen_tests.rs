#![cfg(test)]

use flux_core_screen::{Cell, Kind, Look, Marks, Paint, Underline};

const KINDS: [Kind; 4] = [Kind::Ordinary, Kind::Wide, Kind::WideSpare, Kind::EdgeSpare];
const UNDERLINES: [Underline; 6] = [
    Underline::None,
    Underline::Single,
    Underline::Double,
    Underline::Curly,
    Underline::Dotted,
    Underline::Dashed,
];
const MARKS: [Marks; 6] = [
    Marks::BOLD,
    Marks::ITALIC,
    Marks::DIM,
    Marks::INVERSE,
    Marks::HIDDEN,
    Marks::STRUCK,
];
const CHARACTERS: [char; 8] = ['a', ' ', '\t', '\u{7f}', 'é', '語', '😀', char::MAX];

struct Seeded(u64);

impl Seeded {
    fn next(&mut self, under: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33_u32) % under
    }

    fn byte(&mut self) -> u8 {
        u8::try_from(self.next(256)).expect("under 256")
    }

    fn one_of<T: Copy>(&mut self, of: &[T]) -> T {
        let at = usize::try_from(self.next(u64::try_from(of.len()).expect("a short list")))
            .expect("in the list");
        *of.get(at).expect("in the list")
    }

    fn paint(&mut self) -> Paint {
        match self.next(4) {
            0 => Paint::Default,
            1 => Paint::Named(self.byte()),
            2 => Paint::Indexed(self.byte()),
            _ => Paint::Rgb {
                red: self.byte(),
                green: self.byte(),
                blue: self.byte(),
            },
        }
    }

    fn look(&mut self) -> Look {
        let mut marks = Marks::NONE;
        for mark in MARKS {
            if self.next(2) == 0 {
                marks = marks.with(mark);
            }
        }
        Look {
            foreground: self.paint(),
            background: self.paint(),
            marks,
            underline: self.one_of(&UNDERLINES),
            underline_color: self.paint(),
        }
    }
}

#[test]
fn a_cell_is_sixteen_bytes() {
    assert_eq!(size_of::<Cell>(), 16);
}

#[test]
fn the_empty_cell_is_all_zero_and_has_no_character_and_the_default_look() {
    assert!(Cell::EMPTY.is_empty());
    assert_eq!(Cell::EMPTY, Cell::default());
    assert_eq!(Cell::EMPTY.character(), None);
    assert_eq!(Cell::EMPTY.kind(), Kind::Ordinary);
    assert_eq!(Cell::EMPTY.look(), Look::default());
    assert_eq!(Cell::blank(Look::default()), Cell::EMPTY);
}

#[test]
fn every_cell_gives_back_what_it_was_made_of() {
    let mut seeded = Seeded(1);
    for _ in 0..200_000_u32 {
        let (character, kind, look) = (
            seeded.one_of(&CHARACTERS),
            seeded.one_of(&KINDS),
            seeded.look(),
        );
        let cell = Cell::new(character, kind, look);
        assert_eq!(
            (cell.character(), cell.kind(), cell.look()),
            (Some(character), kind, look),
            "{character:?} {kind:?} {look:?}"
        );
        assert!(!cell.is_empty());
    }
}

#[test]
fn every_character_there_is_fits_a_cell() {
    for character in '\u{1}'..=char::MAX {
        let cell = Cell::new(character, Kind::Wide, Look::default());
        assert_eq!(cell.character(), Some(character));
        assert_eq!(cell.kind(), Kind::Wide);
        assert_eq!(cell.look(), Look::default());
    }
}

// One field at its fullest beside the others at nought, and the
// other way about: no field's bits reach its neighbor's.
#[test]
fn no_field_spills_into_another() {
    let full = Paint::Rgb {
        red: 255,
        green: 255,
        blue: 255,
    };
    let looks = [
        Look {
            foreground: full,
            ..Look::default()
        },
        Look {
            background: full,
            ..Look::default()
        },
        Look {
            underline_color: full,
            ..Look::default()
        },
        Look {
            marks: MARKS.iter().fold(Marks::NONE, |all, mark| all.with(*mark)),
            ..Look::default()
        },
        Look {
            underline: Underline::Dashed,
            ..Look::default()
        },
    ];
    for look in looks {
        for (character, kind) in [('\u{1}', Kind::Ordinary), (char::MAX, Kind::EdgeSpare)] {
            let cell = Cell::new(character, kind, look);
            assert_eq!(
                (cell.character(), cell.kind(), cell.look()),
                (Some(character), kind, look)
            );
        }
        let blank = Cell::blank(look);
        assert_eq!((blank.character(), blank.look()), (None, look));
        assert!(!blank.is_empty());
    }
}

// Black by its name is not the default: a name's number is kept as
// itself and one, so that nought can mean "nothing asked".
#[test]
fn a_named_black_is_not_the_default_color() {
    let look = Look {
        foreground: Paint::Named(0),
        background: Paint::Named(0),
        ..Look::default()
    };
    let cell = Cell::blank(look);
    assert!(!cell.is_empty());
    assert_eq!(cell.look(), look);
    assert_ne!(cell.look(), Look::default());
}

#[test]
fn marks_are_set_and_taken_away_one_by_one() {
    let marks = Marks::BOLD.with(Marks::STRUCK);
    assert!(marks.has(Marks::BOLD) && marks.has(Marks::STRUCK));
    assert!(!marks.has(Marks::ITALIC));
    assert_eq!(marks.without(Marks::BOLD), Marks::STRUCK);
    assert_eq!(marks.without(marks), Marks::NONE);
}
