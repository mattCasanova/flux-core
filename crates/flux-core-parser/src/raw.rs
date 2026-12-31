use crate::numbers::Numbers;
use crate::osc::Osc;

// Whether the machine reads on. A caller that must act between two
// things a program sent stops it just after the byte that ended the
// first.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    On,
    Stop,
}

// What the machine finds, before anything says what it means: text,
// a control, and each kind of sequence with its numbers and marks.
// `Parser` is built on this, and it is what the machine is held to
// `vte`'s machine by.
pub trait Raw {
    fn ascii(&mut self, run: &[u8]);
    fn text(&mut self, run: &str);
    fn character(&mut self, character: char);
    // A C0 control, or a C1 by its byte, 0x80 to 0x9F.
    fn control(&mut self, byte: u8);
    fn escape(&mut self, intermediates: &[u8], ignored: bool, last: u8) -> Flow;
    fn csi(&mut self, numbers: &Numbers, intermediates: &[u8], ignored: bool, last: u8) -> Flow;
    fn osc(&mut self, osc: &Osc<'_>, ended_by_bell: bool) -> Flow;
    // A string of data (DCS): its head, each byte, its end.
    fn string_begins(&mut self, numbers: &Numbers, intermediates: &[u8], ignored: bool, last: u8);
    fn string_byte(&mut self, byte: u8);
    fn string_ends(&mut self);
}
