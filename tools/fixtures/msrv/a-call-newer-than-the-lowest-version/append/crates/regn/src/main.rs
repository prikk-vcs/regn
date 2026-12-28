
/// Planted: `Vec::pop_if` is stable since Rust 1.86.
pub fn planted(values: &mut Vec<u8>) -> Option<u8> {
    values.pop_if(|value| *value == 0)
}
