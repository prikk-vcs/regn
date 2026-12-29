
// Planted: a macro that writes a whole attribute from a variable, so that the file shows none.
macro_rules! planted {
    ($attribute:tt $item:item) => {
        # $attribute
        $item
    };
}
