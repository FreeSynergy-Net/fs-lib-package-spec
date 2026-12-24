//! Pattern: Guard - The ONE complete list of the Unicode format characters (general category `Cf`) and the line separators.

/// The ranges of the Unicode general category `Cf` (format characters), as of Unicode 16, in order. The standard library has no category
/// table, so the list is written out here ONCE; every crate of ours that must refuse invisible characters asks [`is_format_character`]
/// instead of keeping its own shorter list.
const FORMAT_RANGES: [(u32, u32); 21] = [
    (0x00AD, 0x00AD),
    (0x0600, 0x0605),
    (0x061C, 0x061C),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x0890, 0x0891),
    (0x08E2, 0x08E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

/// Whether `c` is an invisible format character (Unicode category `Cf`: the bidirectional marks and overrides, the zero-width marks, the
/// soft hyphen, the byte order mark, the tag characters) or the line or paragraph separator (`U+2028`, `U+2029`). Such a character changes
/// how a text is shown or where a line ends, so no name, place or single-line text of a package may hold one.
#[must_use]
pub fn is_format_character(c: char) -> bool {
    let code = u32::from(c);
    code == 0x2028
        || code == 0x2029
        || FORMAT_RANGES
            .iter()
            .any(|&(low, high)| (low..=high).contains(&code))
}
