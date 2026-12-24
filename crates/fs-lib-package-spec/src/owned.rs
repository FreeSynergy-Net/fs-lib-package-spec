//! Pattern: Guard - The names a package may own, provide, obsolete or conflict with.

use crate::refusal::SpecRefusal;
use crate::spec::PackageSpec;

/// The names a package may own, provide, obsolete or conflict with must start with this word: the package manager removes an obsoleted
/// package as root, so a signed package of ours must never be able to name a package of the system (`openssh-server`, `sudo`).
pub const OWNED_PREFIX: &str = "fs-";

/// The written-out list of names that are NOT `fs-` names and may still be provided, obsoleted or conflicted with, each with its reason.
/// A name is added here only with a security row.
pub const LEGACY_NAMES: [(&str, &str); 1] = [(
    "freesynergy-form-source",
    "the capability the forms host provides (`Provides: freesynergy-form-source = 2`), so a program can require the host's form source",
)];

/// Packages of OTHER projects whose names also start with `fs-` (each with its reason). The prefix alone cannot tell them from ours, and
/// the package manager removes an obsoleted package as root, so these names (and any `<name>-...` below them) are refused. A name is added
/// here with a security row, whenever a foreign `fs-` package is found in a distribution. The prefix check stays the floor: this list only
/// narrows it.
pub const FOREIGN_FS_NAMES: [(&str, &str); 1] = [(
    "fs-uae",
    "the Amiga emulator of a distribution (`fs-uae`, `fs-uae-launcher`), not ours",
)];

fn foreign(name: &str) -> bool {
    FOREIGN_FS_NAMES.iter().any(|(foreign, _)| {
        name == *foreign
            || name
                .strip_prefix(foreign)
                .is_some_and(|rest| rest.starts_with('-'))
    })
}

fn ours(name: &str) -> Result<(), SpecRefusal> {
    if foreign(name) {
        return Err(SpecRefusal::NotOurName);
    }
    if name.starts_with(OWNED_PREFIX) || LEGACY_NAMES.iter().any(|(legacy, _)| *legacy == name) {
        Ok(())
    } else {
        Err(SpecRefusal::NotOurName)
    }
}

impl PackageSpec {
    /// The package itself and everything it provides, obsoletes or conflicts with is ours (`requires` may name system packages).
    pub(crate) fn check_ownership(&self) -> Result<(), SpecRefusal> {
        ours(&self.name)?;
        for (name, _) in &self.provides {
            ours(name)?;
        }
        for o in &self.obsoletes {
            ours(&o.name)?;
        }
        self.conflicts.iter().try_for_each(|c| ours(c))
    }
}
