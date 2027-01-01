use super::*;

#[derive(Clone)]
pub enum ColorPickerEvent {
    Change(Hsla),
    /// The user finished editing the color (release, confirmation, or blur).
    Commit,
}
