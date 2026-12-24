//! Pattern: Guard - The rules for one place (an absolute path of plain parts) and one mode, and for the characters a name must not hold.

use crate::refusal::SpecRefusal;
use crate::roots::INSTALL_ROOTS;

/// The longest place or name this description accepts.
pub(crate) const PLACE_MAX: usize = 1024;

/// The parts of an absolute place, or why it is refused.
pub(crate) fn place_parts(place: &str) -> Result<Vec<&str>, SpecRefusal> {
    let Some(rest) = place.strip_prefix('/') else {
        return Err(SpecRefusal::BadPlace);
    };
    if place.len() > PLACE_MAX || rest.is_empty() || place.chars().any(unsafe_in_name) {
        return Err(SpecRefusal::BadPlace);
    }
    let parts: Vec<&str> = rest.split('/').collect();
    if parts
        .iter()
        .any(|p| p.is_empty() || *p == "." || *p == "..")
    {
        return Err(SpecRefusal::BadPlace);
    }
    if !INSTALL_ROOTS.iter().any(|root| root.takes(place)) {
        return Err(SpecRefusal::ForbiddenPlace);
    }
    Ok(parts)
}

/// Only the permission bits, and nothing a group or others can write. Setuid, setgid and sticky are refused: a package installs as root.
pub(crate) fn plain_mode(mode: u16) -> Result<u16, SpecRefusal> {
    if mode & 0o7000 != 0 || mode & 0o022 != 0 || mode > 0o777 {
        Err(SpecRefusal::BadMode)
    } else {
        Ok(mode)
    }
}

/// A character that must not reach a header, a control file, a spec text or an XML attribute: every control character (a line break and a
/// tab included), and the invisible format characters that change how text is shown or break a line (the bidirectional marks and
/// overrides, the zero-width marks, the line and paragraph separators, the byte order mark).
pub(crate) fn hostile(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{2069}'
                | '\u{061C}'
                | '\u{FEFF}'
        )
}

/// A character a place or a link target must not hold: the hostile ones above, and the characters a text form of a package (an RPM
/// `%files` list, a conffiles list) reads as more than a name: `%`, the glob characters `* ? [ ] { }`, the quotes and the backslash.
pub(crate) fn unsafe_in_name(c: char) -> bool {
    hostile(c)
        || matches!(
            c,
            '%' | '*' | '?' | '[' | ']' | '{' | '}' | '"' | '\'' | '`' | '\\'
        )
}
