// What a program has switched on, each on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Modes(u32);

impl Modes {
    // A line that reaches the last column goes on in the next row.
    pub const WRAP: Self = Self(1);
    // Rows are counted from the region's top, and the cursor is held
    // inside it.
    pub const ORIGIN: Self = Self(1 << 1);
    // The other screen is in front: no row of it goes to wait.
    pub const OTHER_SCREEN: Self = Self(1 << 2);

    // As a screen starts.
    pub const AT_FIRST: Self = Self::WRAP;

    #[must_use]
    pub const fn with(self, modes: Self) -> Self {
        Self(self.0 | modes.0)
    }

    #[must_use]
    pub const fn without(self, modes: Self) -> Self {
        Self(self.0 & !modes.0)
    }

    #[must_use]
    pub const fn has(self, modes: Self) -> bool {
        self.0 & modes.0 == modes.0
    }
}
