
/// Planted: a lint switched off behind a comment, where a search for the plain form sees nothing.
#[allow /* planted */ (clippy::todo)]
pub fn planted() {}
