use crate::kinds::{Charset, CharsetSlot};
use crate::sink::Sink;

const fn slot(mark: u8) -> Option<CharsetSlot> {
    match mark {
        b'(' => Some(CharsetSlot::G0),
        b')' => Some(CharsetSlot::G1),
        b'*' => Some(CharsetSlot::G2),
        b'+' => Some(CharsetSlot::G3),
        _ => None,
    }
}

fn charset<S: Sink>(sink: &mut S, mark: u8, charset: Charset) {
    if let Some(slot) = slot(mark) {
        sink.set_charset(slot, charset);
    }
}

// What an escape means. One with no meaning here makes no call:
// `ESC \` among them, which only ends a string.
pub(crate) fn escape<S: Sink>(sink: &mut S, intermediates: &[u8], last: u8) {
    match (last, intermediates) {
        (b'B', [mark]) => charset(sink, *mark, Charset::Ascii),
        (b'0', [mark]) => charset(sink, *mark, Charset::LineDrawing),
        (b'D', []) => sink.line_feed(),
        (b'E', []) => {
            sink.line_feed();
            sink.carriage_return();
        }
        (b'H', []) => sink.set_tab_stop(),
        (b'M', []) => sink.reverse_index(),
        (b'Z', []) => sink.identify(None),
        (b'c', []) => sink.reset(),
        (b'7', []) => sink.save_cursor(),
        (b'8', []) => sink.restore_cursor(),
        (b'8', [b'#']) => sink.alignment_test(),
        (b'=', []) => sink.set_keypad_application(),
        (b'>', []) => sink.unset_keypad_application(),
        _ => {}
    }
}
