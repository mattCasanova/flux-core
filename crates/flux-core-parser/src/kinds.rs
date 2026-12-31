#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineErase {
    Right,
    Left,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScreenErase {
    Below,
    Above,
    All,
    // The lines that have left the screen.
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabClear {
    Current,
    All,
}

// The four places a program can put a set of characters; shift-in
// and shift-out pick between the first two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CharsetSlot {
    G0,
    G1,
    G2,
    G3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Charset {
    Ascii,
    LineDrawing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CursorShape {
    Block,
    Underline,
    Beam,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CursorStyle {
    pub shape: CursorShape,
    pub blinking: bool,
}

// The Kitty keyboard protocol's modes, as the five bits a program
// sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyboardModes(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyboardApply {
    Replace,
    Union,
    Difference,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModifyOtherKeys {
    Reset,
    EnableExceptWellDefined,
    EnableAll,
}

// Which way text runs (`CSI … SP k`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextPath {
    Default,
    LeftToRight,
    RightToLeft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextUpdate {
    ImplementationDependant,
    DataToPresentation,
    PresentationToData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Link<'a> {
    pub id: Option<&'a str>,
    pub uri: &'a str,
}
