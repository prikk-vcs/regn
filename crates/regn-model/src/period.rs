//! A period: when work was done, as its speaker says it.

#[cfg(test)]
mod tests;

use core::fmt;

/// A period: a year, a month, or a first and a last month.
///
/// It is written `YYYY`, `YYYY-MM` or `YYYY-MM/YYYY-MM`, with ASCII digits only. A month is
/// from 01 to 12, and the last month is not before the first. **A period has no day:** a month
/// is enough to place work, and less to tell about a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period(String);

impl Period {
    /// Returns `text` as a period, or `None` where it has none of the three shapes, names a
    /// month outside 01 to 12, or ends before it begins.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let in_order = match text.split_once('/') {
            None => is_a_year(text) || is_a_month(text),
            // Both sides have the same seven ASCII characters, so the order of the texts is
            // the order of the months.
            Some((first, last)) => is_a_month(first) && is_a_month(last) && first <= last,
        };
        in_order.then(|| Self(text.to_owned()))
    }
}

/// Writes the period as the text that it was built from.
impl fmt::Display for Period {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Says whether `text` is `YYYY`.
fn is_a_year(text: &str) -> bool {
    text.len() == 4 && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Says whether `text` is `YYYY-MM`, with a month from 01 to 12.
fn is_a_month(text: &str) -> bool {
    text.split_once('-').is_some_and(|(year, month)| {
        let two_digits = month.len() == 2 && month.bytes().all(|byte| byte.is_ascii_digit());
        // Two ASCII digits are ordered as the numbers that they spell.
        is_a_year(year) && two_digits && ("01"..="12").contains(&month)
    })
}
