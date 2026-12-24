//! Pattern: Guard - the extra executables a module or kernel package may carry beside its service (a short-lived helper such as a
//! capture binary): the names, the stem rule, the ceiling. The files themselves are matched against the list by `PackageSpec::check`.

use crate::layout::InstallRow;

/// The most extra executables one package may carry beside its service.
pub const MAX_EXTRA_BINARIES: usize = 4;

/// The longest name of an extra binary.
pub const EXTRA_BINARY_MAX_LEN: usize = 48;

/// Why the extra executables of a package are refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtraBinaryRefusal {
    /// The row has no service (only the module and kernel service rows may carry extra binaries).
    NotAllowed,
    /// The package name is not the prefix of its kind, so it has no stem.
    NoStem,
    /// The name does not start with the stem of the package and `-` (`fs-capture-take` for `fs-module-capture`): the libexec folder is
    /// shared across packages, so a name must never be another package's.
    WrongStem,
    /// The name is longer than [`EXTRA_BINARY_MAX_LEN`], holds a character other than a lower-case letter, a digit or `-` (no dot, slash,
    /// space or format character), or nothing follows the stem.
    BadName,
    /// The same name twice.
    Twice,
    /// More than [`MAX_EXTRA_BINARIES`].
    TooMany,
    /// A listed name is not a file of the service folder, or a file of the service folder is neither the service nor listed (the list
    /// and the build must match both ways).
    ListAndFilesDiffer,
}

/// The stem of a package: `fs-module-capture` gives `fs-capture`; a kernel package keeps its whole name (`fs-kernel-capture`), so a
/// kernel part and a module of the same rest never share a stem.
fn stem(prefix: &str, package: &str) -> Option<String> {
    let rest = package
        .strip_prefix(prefix)
        .filter(|rest| !rest.is_empty())?;
    Some(if prefix == "fs-module-" {
        format!("fs-{rest}")
    } else {
        package.to_owned()
    })
}

impl InstallRow {
    /// The extra executables of the package `package`, checked: the list of its manifest (`module.toml` `extra_binaries`, the only
    /// list). Only a row with a service takes any; each name starts with the stem of the package and `-`, is a plain word, and the list
    /// has no duplicate and at most [`MAX_EXTRA_BINARIES`] names.
    ///
    /// # Errors
    /// [`ExtraBinaryRefusal`].
    pub fn extra_binaries<'a>(
        &self,
        package: &str,
        names: &'a [String],
    ) -> Result<&'a [String], ExtraBinaryRefusal> {
        if names.is_empty() {
            return Ok(names);
        }
        if self.libexec.is_none() || self.own.is_empty() {
            return Err(ExtraBinaryRefusal::NotAllowed);
        }
        let stem = stem(self.prefix, package).ok_or(ExtraBinaryRefusal::NoStem)?;
        if names.len() > MAX_EXTRA_BINARIES {
            return Err(ExtraBinaryRefusal::TooMany);
        }
        for (i, name) in names.iter().enumerate() {
            let Some(rest) = name
                .strip_prefix(&stem)
                .and_then(|rest| rest.strip_prefix('-'))
            else {
                return Err(ExtraBinaryRefusal::WrongStem);
            };
            let plain = !rest.is_empty()
                && name.len() <= EXTRA_BINARY_MAX_LEN
                && name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
            if !plain {
                return Err(ExtraBinaryRefusal::BadName);
            }
            if names[..i].contains(name) {
                return Err(ExtraBinaryRefusal::Twice);
            }
        }
        Ok(names)
    }
}
