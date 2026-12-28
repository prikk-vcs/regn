
/// Planted: an `unsafe` block.
pub fn planted() -> u8 {
    unsafe { std::hint::unreachable_unchecked() }
}
