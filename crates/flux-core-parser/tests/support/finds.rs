use flux_core_judge::{Cut, Found, pieces};
use flux_core_parser::{Flow, Machine, Numbers, Osc, Raw};

// What the core's machine finds, in the judge's words.
#[derive(Default)]
struct Finds(Vec<Found>);

fn all(numbers: &Numbers) -> Vec<Vec<u16>> {
    numbers.iter().map(<[u16]>::to_vec).collect()
}

impl Raw for Finds {
    fn ascii(&mut self, run: &[u8]) {
        self.0
            .extend(run.iter().map(|byte| Found::Character(char::from(*byte))));
    }

    fn text(&mut self, run: &str) {
        self.0.extend(run.chars().map(Found::Character));
    }

    fn character(&mut self, character: char) {
        self.0.push(Found::Character(character));
    }

    fn control(&mut self, byte: u8) {
        self.0.push(Found::Control(byte));
    }

    fn escape(&mut self, intermediates: &[u8], ignored: bool, last: u8) -> Flow {
        self.0.push(Found::Escape {
            intermediates: intermediates.to_vec(),
            ignored,
            last,
        });
        Flow::On
    }

    fn csi(&mut self, numbers: &Numbers, intermediates: &[u8], ignored: bool, last: u8) -> Flow {
        self.0.push(Found::Csi {
            numbers: all(numbers),
            intermediates: intermediates.to_vec(),
            ignored,
            last,
        });
        Flow::On
    }

    fn osc(&mut self, osc: &Osc<'_>, ended_by_bell: bool) -> Flow {
        self.0.push(Found::Osc {
            parts: osc.parts().map(<[u8]>::to_vec).collect(),
            ended_by_bell,
        });
        Flow::On
    }

    fn string_begins(&mut self, numbers: &Numbers, intermediates: &[u8], ignored: bool, last: u8) {
        self.0.push(Found::StringBegins {
            numbers: all(numbers),
            intermediates: intermediates.to_vec(),
            ignored,
            last,
        });
    }

    fn string_byte(&mut self, byte: u8) {
        self.0.push(Found::StringByte(byte));
    }

    fn string_ends(&mut self) {
        self.0.push(Found::StringEnds);
    }
}

pub(crate) fn found(bytes: &[u8], cut: Cut) -> Vec<Found> {
    let short = found_by(Machine::new(), bytes, cut);
    assert_eq!(
        found_by(Machine::table_only(), bytes, cut),
        short,
        "the table and the short way differ"
    );
    short
}

fn found_by(mut machine: Machine, bytes: &[u8], cut: Cut) -> Vec<Found> {
    let mut finds = Finds::default();
    for read in pieces(bytes, cut) {
        assert_eq!(
            machine.advance(read, &mut finds),
            read.len(),
            "a read was not taken whole"
        );
    }
    finds.0
}
