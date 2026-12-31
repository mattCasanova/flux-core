use std::fmt::Debug;

use vte::ansi::{
    Attr, CharsetIndex, ClearMode, CursorShape, CursorStyle, Handler, Hyperlink, KeyboardModes,
    KeyboardModesApplyBehavior, LineClearMode, Mode, ModifyOtherKeys, PrivateMode, Rgb,
    ScpCharPath, ScpUpdateMode, StandardCharset, TabulationClearMode,
};

use crate::call::{Counted, Written};

// `vte`'s layer calls a screen through `Handler`. `Heard` is that
// screen for the tests: it does nothing but keep what it was told.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard<K>(pub K);

// Every call of `Handler`, once, for both keepers, but three: `input`
// and `set_keyboard_mode` are written out below, and
// `set_mouse_cursor_icon` (OSC 22) cannot be heard at all, since its
// argument's type is in a crate the core does not name. The names of
// the arguments are `vte`'s own where it gives them one.
macro_rules! every_call {
    ($keeper:ident) => {
        $keeper! {
            set_title(title: Option<String>)
            set_cursor_style(style: Option<CursorStyle>)
            set_cursor_shape(shape: CursorShape)
            goto(line: i32, col: usize)
            goto_line(line: i32)
            goto_col(col: usize)
            insert_blank(count: usize)
            move_up(rows: usize)
            move_down(rows: usize)
            identify_terminal(intermediate: Option<char>)
            device_status(asked: usize)
            move_forward(col: usize)
            move_backward(col: usize)
            move_down_and_cr(row: usize)
            move_up_and_cr(row: usize)
            put_tab(count: u16)
            backspace()
            carriage_return()
            linefeed()
            bell()
            substitute()
            newline()
            set_horizontal_tabstop()
            scroll_up(rows: usize)
            scroll_down(rows: usize)
            insert_blank_lines(rows: usize)
            delete_lines(rows: usize)
            erase_chars(count: usize)
            delete_chars(count: usize)
            move_backward_tabs(count: u16)
            move_forward_tabs(count: u16)
            save_cursor_position()
            restore_cursor_position()
            clear_line(mode: LineClearMode)
            clear_screen(mode: ClearMode)
            clear_tabs(mode: TabulationClearMode)
            set_tabs(interval: u16)
            reset_state()
            reverse_index()
            terminal_attribute(attr: Attr)
            set_mode(mode: Mode)
            unset_mode(mode: Mode)
            report_mode(mode: Mode)
            set_private_mode(mode: PrivateMode)
            unset_private_mode(mode: PrivateMode)
            report_private_mode(mode: PrivateMode)
            set_scrolling_region(top: usize, bottom: Option<usize>)
            set_keypad_application_mode()
            unset_keypad_application_mode()
            set_active_charset(index: CharsetIndex)
            configure_charset(index: CharsetIndex, charset: StandardCharset)
            set_color(index: usize, color: Rgb)
            dynamic_color_sequence(prefix: String, index: usize, terminator: &str)
            reset_color(index: usize)
            clipboard_store(clipboard: u8, base64: &[u8])
            clipboard_load(clipboard: u8, terminator: &str)
            decaln()
            push_title()
            pop_title()
            text_area_size_pixels()
            text_area_size_chars()
            set_hyperlink(link: Option<Hyperlink>)
            report_keyboard_mode()
            push_keyboard_mode(mode: KeyboardModes)
            pop_keyboard_modes(to_pop: u16)
            set_modify_other_keys(mode: ModifyOtherKeys)
            report_modify_other_keys()
            set_scp(char_path: ScpCharPath, update_mode: ScpUpdateMode)
        }
    };
}

fn shown<T: Debug>(value: &T) -> &dyn Debug {
    value
}

macro_rules! written {
    ($( $name:ident ( $( $arg:ident : $kind:ty ),* ) )*) => {
        $(
            fn $name(&mut self $(, $arg: $kind)*) {
                self.0.named(stringify!($name), &[$( shown(&$arg) ),*]);
            }
        )*
    };
}

macro_rules! counted {
    ($( $name:ident ( $( $arg:ident : $kind:ty ),* ) )*) => {
        $(
            fn $name(&mut self $(, _: $kind)*) {
                self.0.calls += 1;
            }
        )*
    };
}

macro_rules! named {
    ($( $name:ident ( $( $arg:ident : $kind:ty ),* ) )*) => {
        &[$( stringify!($name) ),*]
    };
}

// The name of every call a keeper can be told of through the list
// above, for a test that none is left unmapped.
pub const CALLS: &[&str] = every_call!(named);

impl Handler for Heard<Written> {
    fn input(&mut self, c: char) {
        self.0.character(c);
    }

    fn set_keyboard_mode(&mut self, mode: KeyboardModes, behavior: KeyboardModesApplyBehavior) {
        let how = match behavior {
            KeyboardModesApplyBehavior::Replace => "replace",
            KeyboardModesApplyBehavior::Union => "union",
            KeyboardModesApplyBehavior::Difference => "difference",
        };
        self.0
            .named("set_keyboard_mode", &[shown(&mode), shown(&how)]);
    }

    every_call!(written);
}

impl Handler for Heard<Counted> {
    fn input(&mut self, _: char) {
        self.0.characters += 1;
    }

    fn set_keyboard_mode(&mut self, _: KeyboardModes, _: KeyboardModesApplyBehavior) {
        self.0.calls += 1;
    }

    every_call!(counted);
}
