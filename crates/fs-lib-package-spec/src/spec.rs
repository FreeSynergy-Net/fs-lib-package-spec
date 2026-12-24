//! Pattern: Value Object - The description of one package and the checks over the whole of it.

use crate::file::{Link, SpecFile};
use crate::refusal::SpecRefusal;
use crate::relation::{Obsolete, Req};
use crate::roots::EXTERNAL_LINK_TARGETS;

/// Everything a package needs (data: `noarch`; a module with a binary: its CPU).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageSpec {
    /// The package name.
    pub name: String,
    /// `noarch` for data, `x86_64` or `aarch64` for a package with a binary.
    pub arch: String,
    /// The version.
    pub version: String,
    /// The release (revision) of the version.
    pub release: String,
    /// The license text word.
    pub license: String,
    /// One line.
    pub summary: String,
    /// The long text.
    pub description: String,
    /// The home page.
    pub url: Option<String>,
    /// Files and folders.
    pub files: Vec<SpecFile>,
    /// Symbolic links (not every container has them: the MSI is made from `files`).
    pub links: Vec<Link>,
    /// What it needs.
    pub requires: Vec<Req>,
    /// Extra `Provides: <name> = <version>` besides the package itself.
    pub provides: Vec<(String, String)>,
    /// The older packages this one replaces (never a `Provides` of the old name).
    pub obsoletes: Vec<Obsolete>,
    /// A package that cannot be installed beside this one (both own the same files).
    pub conflicts: Vec<String>,
    /// Seconds since 1970 for a reproducible package (`SOURCE_DATE_EPOCH`). Always given: a writer never reads a clock, so it compiles
    /// for `wasm32-unknown-unknown` and the same description gives the same bytes.
    pub source_date: u32,
}

impl PackageSpec {
    /// The checks over the whole description, which the writers call first: no two parts on one place, nothing below a file or a link, and
    /// every link points at a part of the package (or is on [`EXTERNAL_LINK_TARGETS`]).
    ///
    /// # Errors
    /// [`SpecRefusal::BadWord`], [`SpecRefusal::NotOurName`], [`SpecRefusal::BadText`], [`SpecRefusal::Clash`] or [`SpecRefusal::LinkLeavesThePackage`].
    pub fn check(&self) -> Result<(), SpecRefusal> {
        self.check_words()?;
        let mut places: Vec<(&str, bool)> = Vec::new();
        for f in &self.files {
            places.push((f.dest(), f.bytes().is_none()));
        }
        for l in &self.links {
            places.push((l.dest(), false));
        }
        for (i, (one, _)) in places.iter().enumerate() {
            for (j, (other, other_is_dir)) in places.iter().enumerate() {
                if i == j {
                    continue;
                }
                let below = one.starts_with(&format!("{other}/"));
                if one == other || (below && !other_is_dir) {
                    return Err(SpecRefusal::Clash);
                }
            }
        }
        for l in &self.links {
            let there = l.resolved();
            let own = places.iter().any(|(place, is_dir)| {
                *place == there || (*is_dir && there.starts_with(&format!("{place}/")))
            });
            if !own && !EXTERNAL_LINK_TARGETS.contains(&there.as_str()) {
                return Err(SpecRefusal::LinkLeavesThePackage);
            }
        }
        Ok(())
    }
}
