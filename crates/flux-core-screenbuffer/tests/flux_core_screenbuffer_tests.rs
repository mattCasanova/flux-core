#![cfg(test)]

use flux_core_parser::Sink as _;
use flux_core_screenbuffer::{
    Cell, Kind, Look, Marks, Paint, ScreenBuffer, Told, Underline, alike, low_bytes,
};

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

const FULL: Look = Look {
    foreground: Paint::Indexed(255),
    background: Paint::Named(255),
    marks: Marks::BOLD.with(Marks::STRUCK).with(Marks::DIM),
    underline: Underline::Dashed,
    underline_color: Paint::Rgb {
        red: 255,
        green: 255,
        blue: 255,
    },
};

fn whole(look: Look) -> Cell {
    Cell::new('x', Kind::Wide, look).wrapping(true)
}

// The pen is a cell changed a field at a time: each change must leave
// what packing the whole look anew would.
#[test]
fn a_cell_with_one_color_changed_is_the_cell_packed_whole() {
    let paints = [
        Paint::Default,
        Paint::Named(0),
        Paint::Named(255),
        Paint::Indexed(200),
        Paint::Rgb {
            red: 255,
            green: 1,
            blue: 254,
        },
    ];
    for look in [Look::default(), FULL] {
        for paint in paints {
            let foreground = Look {
                foreground: paint,
                ..look
            };
            let background = Look {
                background: paint,
                ..look
            };
            let underline_color = Look {
                underline_color: paint,
                ..look
            };
            assert_eq!(whole(look).with_foreground(paint), whole(foreground));
            assert_eq!(whole(look).with_background(paint), whole(background));
            assert_eq!(
                whole(look).with_underline_color(paint),
                whole(underline_color)
            );
        }
    }
}

#[test]
fn a_cell_with_a_mark_or_an_underline_changed_is_the_cell_packed_whole() {
    for look in [Look::default(), FULL] {
        for underline in [Underline::None, Underline::Single, Underline::Dashed] {
            let wanted = Look { underline, ..look };
            assert_eq!(whole(look).with_underline(underline), whole(wanted));
        }
        for mark in [Marks::ITALIC, Marks::BOLD] {
            let with = Look {
                marks: look.marks.with(mark),
                ..look
            };
            let without = Look {
                marks: look.marks.without(mark),
                ..look
            };
            assert_eq!(whole(look).marked(mark), whole(with));
            assert_eq!(whole(look).unmarked(mark), whole(without));
        }
        let blank = Look {
            background: look.background,
            ..Look::default()
        };
        assert_eq!(whole(look).background_alone(), Cell::blank(blank));
    }
}

#[test]
fn a_cell_keeps_its_two_marks_apart_from_its_kind_and_look() {
    let cell = Cell::new('x', Kind::WideSpare, Look::default());
    let both = cell.joined_to(true).wrapping(true);
    assert!(both.is_joined_to() && both.wraps());
    assert_eq!(
        (both.kind(), both.look(), both.character()),
        (cell.kind(), cell.look(), cell.character())
    );
    assert_eq!(both.joined_to(false).wrapping(false), cell);
}

// The parser hands a run no control, but a run is taken from any
// caller: one with controls in it is read to its end, and they are
// written as nothing.
#[test]
fn a_run_with_controls_in_it_is_read_to_its_end() {
    let mut buffer = ScreenBuffer::new(10, 2);
    buffer.text("a\u{7}\u{4e2d}\u{7f}b\u{1b}");
    let row: String = buffer
        .rows()
        .cells(0)
        .expect("the first row")
        .iter()
        .filter_map(|cell| cell.character())
        .collect();
    assert_eq!(row, "a\u{4e2d} b");
    assert_eq!(buffer.cursor().column, 4);
}

#[test]
fn a_title_set_is_counted_though_it_is_the_same_one_and_a_reset_is_not() {
    let mut buffer = ScreenBuffer::new(10, 2);
    buffer.set_title(Some("a"));
    buffer.set_title(Some("a"));
    assert_eq!(buffer.titles_set(), 2);
    buffer.pop_title();
    assert_eq!(buffer.titles_set(), 2, "none was put by to put back");
    buffer.push_title();
    buffer.set_title(None);
    buffer.pop_title();
    assert_eq!((buffer.titles_set(), buffer.title()), (4, Some("a")));
    buffer.reset();
    assert_eq!((buffer.titles_set(), buffer.title()), (4, None));
}

// A row as a program leaves one: mostly plain, and now and then one
// cell of another kind, past ASCII, in another look, with a mark
// joined to it, or empty.
fn a_row(seeded: &mut Seeded) -> Vec<Cell> {
    let length = usize::try_from(seeded.next(200)).expect("a short row");
    let plain = seeded.look();
    let odd_one_in = seeded.next(3) * 40;
    let cells = (0..length).map(|_| {
        let odd = odd_one_in != 0 && seeded.next(odd_one_in) == 0;
        if !odd {
            let letter = char::from(b'a' + u8::try_from(seeded.next(26)).expect("a letter"));
            return Cell::new(letter, Kind::Ordinary, plain);
        }
        match seeded.next(5) {
            0 => Cell::new('a', seeded.one_of(&KINDS), plain),
            1 => Cell::new(seeded.one_of(&CHARACTERS), Kind::Ordinary, plain),
            2 => Cell::new('a', Kind::Ordinary, seeded.look()),
            3 => Cell::new('a', Kind::Ordinary, plain).joined_to(true),
            _ => Cell::blank(plain),
        }
    });
    cells.collect()
}

// The same, found a cell at a time through what a cell makes public.
fn told_a_cell_at_a_time(cells: &[Cell], room: usize) -> (Vec<u8>, Told) {
    let read = cells.get(..room.min(cells.len())).expect("no longer");
    let low = |cell: &Cell| {
        let [low, ..] = cell.character().map_or(0, u32::from).to_le_bytes();
        low
    };
    let told = Told {
        taken: read.len(),
        ordinary: read.iter().all(|cell| cell.kind() == Kind::Ordinary),
        ascii: read
            .iter()
            .all(|cell| cell.character().is_none_or(|held| held.is_ascii())),
        one_look: read
            .first()
            .is_none_or(|first| read.iter().all(|cell| cell.looks_like(*first))),
        joined: read.iter().any(|cell| cell.is_joined_to()),
    };
    (read.iter().map(low).collect(), told)
}

#[test]
fn a_row_read_as_bytes_is_what_its_cells_say_one_at_a_time() {
    let mut seeded = Seeded(7);
    let mut seen = [0_u32; 5];
    for _ in 0..20_000_u32 {
        let cells = a_row(&mut seeded);
        // Room for all of it, for more, and for less.
        let room = match seeded.next(3) {
            0 => cells.len(),
            1 => cells.len() + 3,
            _ => cells.len() / 2,
        };
        let mut into = vec![0xAA_u8; room];
        let told = low_bytes(&cells, &mut into);
        let (bytes, expected) = told_a_cell_at_a_time(&cells, room);
        assert_eq!(told, expected, "{cells:?}");
        assert_eq!(into.get(..told.taken), Some(bytes.as_slice()));
        assert!(
            into.iter().skip(told.taken).all(|byte| *byte == 0xAA),
            "nothing is written past what was read"
        );
        for (count, found) in seen.iter_mut().zip([
            told.ordinary && told.ascii && told.one_look && !told.joined,
            !told.ordinary,
            !told.ascii,
            !told.one_look,
            told.joined,
        ]) {
            *count += u32::from(found);
        }
    }
    assert!(seen.iter().all(|count| *count > 1_000), "{seen:?}");
}

#[test]
fn no_cells_and_no_room_are_nothing_read() {
    let nothing = Told {
        taken: 0,
        ordinary: true,
        ascii: true,
        one_look: true,
        joined: false,
    };
    assert_eq!(low_bytes(&[], &mut [0; 4]), nothing);
    let past_ascii = [Cell::new('é', Kind::Wide, Look::default()).joined_to(true)];
    assert_eq!(low_bytes(&past_ascii, &mut []), nothing);
}

#[test]
fn the_wrap_s_mark_and_what_a_cell_holds_are_no_part_of_its_look() {
    let plain = Cell::new('a', Kind::Ordinary, Look::default());
    let row = [
        plain,
        Cell::new('b', Kind::Ordinary, Look::default()),
        plain.wrapping(true),
    ];
    let told = low_bytes(&row, &mut [0; 3]);
    assert!(told.one_look && told.ascii && told.ordinary);
    assert_eq!(alike(&row), 3);
}

#[test]
fn the_cells_alike_from_the_start_are_those_before_the_first_that_looks_otherwise() {
    let mut seeded = Seeded(11);
    assert_eq!(alike(&[]), 0);
    for _ in 0..20_000_u32 {
        let cells = a_row(&mut seeded);
        let mut rest = cells.as_slice();
        let mut runs = Vec::new();
        while !rest.is_empty() {
            let run = alike(rest);
            assert!(run > 0, "a run has its first cell");
            runs.push(run);
            rest = rest.get(run..).expect("no longer than what is left");
        }
        let expected: Vec<usize> = cells
            .chunk_by(|one, next| one.looks_like(*next))
            .map(<[Cell]>::len)
            .collect();
        // A run here is of cells like its first, and `chunk_by` cuts
        // where two neighbors differ: the same, since to look alike
        // is to be equal in what is looked at.
        assert_eq!(runs, expected);
    }
}
