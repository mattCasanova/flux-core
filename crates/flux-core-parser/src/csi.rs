use crate::args::{Args, first};
use crate::kinds::{
    CursorShape, CursorStyle, KeyboardApply, KeyboardModes, LineErase, ModifyOtherKeys,
    ScreenErase, TabClear, TextPath, TextUpdate,
};
use crate::mode::{Mode, PrivateMode};
use crate::numbers::Numbers;
use crate::sgr;
use crate::sink::Sink;

const KEYBOARD_MODE_BITS: u16 = 0b1_1111;
const TAB_INTERVAL: u16 = 8;

// What a CSI means. One with a last byte or a mark not known here
// makes no call.
pub(crate) fn csi<S: Sink>(
    sink: &mut S,
    last_printed: Option<char>,
    numbers: &Numbers,
    intermediates: &[u8],
    last: u8,
) {
    let mut args = Args(numbers.iter());
    match (last, intermediates) {
        (b'm', []) => sgr::looks(sink, numbers),
        (b'h' | b'l', _) => modes(sink, numbers, intermediates, last),
        (b'b', []) => {
            if let Some(character) = last_printed {
                sink.repeat(character, args.or(1));
            }
        }
        (b'c', _) if args.or(0) == 0 => {
            sink.identify(intermediates.first().copied().map(char::from));
        }
        (b'c', _) => {}
        (_, []) => plain(sink, &mut args, last),
        _ => marked(sink, &mut args, intermediates, last),
    }
}

fn plain<'a, S: Sink>(sink: &mut S, args: &mut Args<impl Iterator<Item = &'a [u16]>>, last: u8) {
    match last {
        b'@' => sink.insert_blanks(args.or(1)),
        b'A' => sink.up(args.or(1)),
        b'B' | b'e' => sink.down(args.or(1)),
        b'C' | b'a' => sink.forward(args.or(1)),
        b'D' => sink.backward(args.or(1)),
        b'E' => sink.down_and_return(args.or(1)),
        b'F' => sink.up_and_return(args.or(1)),
        b'G' | b'`' => sink.go_to_column(args.or(1) - 1),
        b'H' | b'f' => {
            let row = args.or(1) - 1;
            sink.go_to(row, args.or(1) - 1);
        }
        b'I' => sink.forward_tabs(args.or(1)),
        b'L' => sink.insert_lines(args.or(1)),
        b'M' => sink.delete_lines(args.or(1)),
        b'P' => sink.delete_characters(args.or(1)),
        b'S' => sink.scroll_up(args.or(1)),
        b'T' => sink.scroll_down(args.or(1)),
        b'X' => sink.erase_characters(args.or(1)),
        b'Z' => sink.backward_tabs(args.or(1)),
        b'd' => sink.go_to_row(args.or(1) - 1),
        b'n' => sink.device_status(args.or(0)),
        b's' => sink.save_cursor(),
        b'u' => sink.restore_cursor(),
        _ => rarer(sink, args, last),
    }
}

fn rarer<'a, S: Sink>(sink: &mut S, args: &mut Args<impl Iterator<Item = &'a [u16]>>, last: u8) {
    let missing = match last {
        b'r' | b't' => 1,
        _ => 0,
    };
    match (last, args.or(missing)) {
        (b'J', 0) => sink.erase_screen(ScreenErase::Below),
        (b'J', 1) => sink.erase_screen(ScreenErase::Above),
        (b'J', 2) => sink.erase_screen(ScreenErase::All),
        (b'J', 3) => sink.erase_screen(ScreenErase::Saved),
        (b'K', 0) => sink.erase_line(LineErase::Right),
        (b'K', 1) => sink.erase_line(LineErase::Left),
        (b'K', 2) => sink.erase_line(LineErase::All),
        (b'g', 0) => sink.clear_tabs(TabClear::Current),
        (b'g', 3) => sink.clear_tabs(TabClear::All),
        (b'r', top) => {
            let bottom = args.0.next().map(first).filter(|bottom| *bottom != 0);
            sink.set_scroll_region(top, bottom);
        }
        (b't', 14) => sink.report_size_in_pixels(),
        (b't', 18) => sink.report_size_in_cells(),
        (b't', 22) => sink.push_title(),
        (b't', 23) => sink.pop_title(),
        _ => {}
    }
}

fn marked<'a, S: Sink>(
    sink: &mut S,
    args: &mut Args<impl Iterator<Item = &'a [u16]>>,
    intermediates: &[u8],
    last: u8,
) {
    match (last, intermediates) {
        (b'W', b"?") if args.or(0) == 5 => sink.set_tabs(TAB_INTERVAL),
        (b'k', b" ") => {
            let path = match args.or(0) {
                0 => TextPath::Default,
                1 => TextPath::LeftToRight,
                2 => TextPath::RightToLeft,
                _ => return,
            };
            let update = match args.or(0) {
                0 => TextUpdate::ImplementationDependant,
                1 => TextUpdate::DataToPresentation,
                2 => TextUpdate::PresentationToData,
                _ => return,
            };
            sink.set_text_path(path, update);
        }
        (b'm', b">") => {
            let mode = match (args.or(1) == 4).then(|| args.or(0)) {
                Some(0) => ModifyOtherKeys::Reset,
                Some(1) => ModifyOtherKeys::EnableExceptWellDefined,
                Some(2) => ModifyOtherKeys::EnableAll,
                _ => return,
            };
            sink.set_modify_other_keys(mode);
        }
        (b'm', b"?") if args.0.next() == Some(&[4]) => sink.report_modify_other_keys(),
        (b'p', b"$") => sink.report_mode(Mode::of(args.or(0))),
        (b'p', b"?$") => sink.report_private_mode(PrivateMode::of(args.or(0))),
        (b'q', b" ") => {
            let asked = args.or(0);
            let shape = match asked {
                0 => None,
                1 | 2 => Some(CursorShape::Block),
                3 | 4 => Some(CursorShape::Underline),
                5 | 6 => Some(CursorShape::Beam),
                _ => return,
            };
            sink.set_cursor_style(shape.map(|shape| CursorStyle {
                shape,
                blinking: asked % 2 == 1,
            }));
        }
        (b'u', b"?") => sink.report_keyboard_modes(),
        (b'u', b"=") => {
            let modes = keyboard_modes(args.or(0));
            let apply = match args.or(1) {
                3 => KeyboardApply::Difference,
                2 => KeyboardApply::Union,
                _ => KeyboardApply::Replace,
            };
            sink.set_keyboard_modes(modes, apply);
        }
        (b'u', b">") => sink.push_keyboard_modes(keyboard_modes(args.or(0))),
        (b'u', b"<") => sink.pop_keyboard_modes(args.or(1)),
        _ => {}
    }
}

fn keyboard_modes(number: u16) -> KeyboardModes {
    KeyboardModes(u8::try_from(number & KEYBOARD_MODE_BITS).unwrap_or(0))
}

// `CSI … h` and `CSI … l`: a call for each number, in order.
fn modes<S: Sink>(sink: &mut S, numbers: &Numbers, intermediates: &[u8], last: u8) {
    let each = Args(numbers.iter()).firsts();
    match (last, intermediates) {
        (b'h', []) => each.for_each(|number| sink.set_mode(Mode::of(number))),
        (b'l', []) => each.for_each(|number| sink.unset_mode(Mode::of(number))),
        (b'h', b"?") => each.for_each(|number| sink.set_private_mode(PrivateMode::of(number))),
        (b'l', b"?") => each.for_each(|number| sink.unset_private_mode(PrivateMode::of(number))),
        _ => {}
    }
}
