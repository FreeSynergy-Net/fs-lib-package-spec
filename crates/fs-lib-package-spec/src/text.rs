//! Pattern: Guard - The floors for the words (names, versions, relations) and the free texts (summary, license, address, description).

use crate::place::hostile;
use crate::refusal::SpecRefusal;
use crate::spec::PackageSpec;

/// ONE word floor for every name, version, release, architecture and relation word of the description: 1 to 128 characters of
/// `A-Z a-z 0-9 + - . _ ~ :`, not starting with `-` or `.`. No space, no line break, no control character, no quote: a value that passes
/// is safe in a control file, a spec and an XML attribute alike, so no writer needs a guard of its own for it.
fn word(text: &str) -> Result<(), SpecRefusal> {
    let plain =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.' | '_' | '~' | ':');
    if text.is_empty()
        || text.len() > 128
        || text.starts_with(['-', '.'])
        || !text.chars().all(plain)
    {
        Err(SpecRefusal::BadWord)
    } else {
        Ok(())
    }
}

/// The bounds of the free texts: a summary, a license expression, a URL and a description.
const SUMMARY_MAX: usize = 200;
const LICENSE_MAX: usize = 128;
const URL_MAX: usize = 2048;
const DESCRIPTION_MAX: usize = 16 * 1024;

/// A text of ONE line: 1 to `max` characters, no control character at all (a line break or a tab included), so it cannot start a second
/// field in a control file, a header or an XML attribute.
fn one_line(text: &str, max: usize) -> Result<(), SpecRefusal> {
    if text.trim().is_empty() || text.len() > max || text.chars().any(hostile) {
        Err(SpecRefusal::BadText)
    } else {
        Ok(())
    }
}

/// The description: several lines, up to the bound; only the line break and the tab are allowed among the control characters.
fn many_lines(text: &str) -> Result<(), SpecRefusal> {
    let control = |c: char| hostile(c) && c != '\n' && c != '\t';
    if text.len() > DESCRIPTION_MAX || text.chars().any(control) {
        Err(SpecRefusal::BadText)
    } else {
        Ok(())
    }
}

/// A license expression (an SPDX expression such as `MIT OR Apache-2.0`): letters, digits, space and `. + - ( )`, one line.
fn license(text: &str) -> Result<(), SpecRefusal> {
    one_line(text, LICENSE_MAX)?;
    let plain =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '+' | '-' | '(' | ')');
    if text.chars().all(plain) {
        Ok(())
    } else {
        Err(SpecRefusal::BadText)
    }
}

/// An address: `http://` or `https://`, one line, no white space, no quote or angle bracket.
fn url(text: &str) -> Result<(), SpecRefusal> {
    one_line(text, URL_MAX)?;
    let scheme = text.starts_with("http://") || text.starts_with("https://");
    if scheme
        && !text
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '"' | '<' | '>'))
    {
        Ok(())
    } else {
        Err(SpecRefusal::BadText)
    }
}

impl PackageSpec {
    pub(crate) fn check_words(&self) -> Result<(), SpecRefusal> {
        one_line(&self.summary, SUMMARY_MAX)?;
        many_lines(&self.description)?;
        license(&self.license)?;
        if let Some(address) = &self.url {
            url(address)?;
        }
        for w in [&self.name, &self.arch, &self.version, &self.release] {
            word(w)?;
        }
        for r in &self.requires {
            word(&r.name)?;
            if let Some(v) = &r.at_least {
                word(v)?;
            }
        }
        for (name, version) in &self.provides {
            word(name)?;
            word(version)?;
        }
        for o in &self.obsoletes {
            word(&o.name)?;
            word(&o.below)?;
        }
        self.conflicts.iter().try_for_each(|c| word(c))?;
        self.check_ownership()
    }
}
