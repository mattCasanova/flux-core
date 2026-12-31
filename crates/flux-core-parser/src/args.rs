// The numbers of a CSI, taken in order. Only the first of a number's
// sub-numbers is read here: looks alone read the rest.
pub(crate) struct Args<I>(pub(crate) I);

impl<'a, I: Iterator<Item = &'a [u16]>> Args<I> {
    // A number left out and a 0 both stand for the default.
    pub(crate) fn or(&mut self, default: u16) -> u16 {
        match self.0.next() {
            Some([first, ..]) if *first != 0 => *first,
            _ => default,
        }
    }

    pub(crate) fn firsts(self) -> impl Iterator<Item = u16> {
        self.0.map(first)
    }
}

pub(crate) fn first(number: &[u16]) -> u16 {
    number.first().copied().unwrap_or(0)
}
