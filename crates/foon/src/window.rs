//! What a picture widget tells its window of the pointer.

/// The pointer over a picture, which brings back nothing in a call's window.
#[derive(Debug, Default)]
pub struct Activity;

impl Activity {
    pub(crate) fn new() -> Self {
        Activity
    }

    /// Whether the window must show controls it hid: a call's window hides none.
    pub fn touch(&self) -> bool {
        false
    }
}
