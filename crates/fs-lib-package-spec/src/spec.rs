//! Pattern: Value Object - The description of one package and the checks over the whole of it.

use crate::extra::ExtraBinaryRefusal;
use crate::file::{Link, SpecFile};
use crate::layout::InstallRow;
use crate::prefix::{CapabilityPrefix, MAX_PREFIXES, namespaces_place, namespaces_text};
use crate::refusal::SpecRefusal;
use crate::relation::{Obsolete, PackageKind, Req};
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
    /// What the package is: only a module may declare capability prefixes.
    pub kind: PackageKind,
    /// The capability prefixes a module declares, sorted, without a duplicate, at most [`MAX_PREFIXES`]. They travel as the file
    /// `namespaces.toml` of the module (see [`namespaces_place`], [`namespaces_text`]), which must be in `files` with exactly those bytes.
    pub capability_prefixes: Vec<CapabilityPrefix>,
    /// The extra executables of a module or kernel package beside its service (`module.toml` `extra_binaries`, the only list): each a
    /// file of the service folder, named with the stem of the package; list and files must match both ways (see
    /// [`InstallRow::extra_binaries`]).
    pub extra_binaries: Vec<String>,
}

impl PackageSpec {
    /// The checks over the whole description, which the writers call first: no two parts on one place, nothing below a file or a link, and
    /// every link points at a part of the package (or is on [`EXTERNAL_LINK_TARGETS`]).
    ///
    /// # Errors
    /// [`SpecRefusal::BadWord`], [`SpecRefusal::NotOurName`], [`SpecRefusal::BadText`], [`SpecRefusal::Clash`] or [`SpecRefusal::LinkLeavesThePackage`].
    pub fn check(&self) -> Result<(), SpecRefusal> {
        self.check_words()?;
        self.check_prefixes()?;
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
        self.check_kind_folders()
    }

    /// The rows are a rule: a kind without an install row is refused, and every file, folder and link lies inside the folders of the
    /// row of the package's own kind (so a theme can never ship a module service or a command link).
    fn check_kind_folders(&self) -> Result<(), SpecRefusal> {
        let row = self
            .kind
            .install_row()
            .map_err(|_| SpecRefusal::NoInstallRow)?;
        for file in &self.files {
            if !row.takes(&self.name, file.dest(), file.bytes().is_none()) {
                return Err(SpecRefusal::OutsideKindFolders);
            }
        }
        let command = format!("/usr/bin/{}", self.name);
        for link in &self.links {
            if !row.takes_link(&self.name, link.dest()) {
                return Err(SpecRefusal::OutsideKindFolders);
            }
            // a link in /usr/bin is named exactly like the package (a program shadows no other command, not even the starter); a
            // kernel package's link also points into its own service folder (a module and every other kind has no link folder at all)
            if link.dest().starts_with("/usr/bin/") {
                let own_service = row
                    .libexec
                    .is_some_and(|libexec| link.resolved().starts_with(&format!("{libexec}/")));
                if link.dest() != command || (self.kind == PackageKind::Kernel && !own_service) {
                    return Err(SpecRefusal::OutsideKindFolders);
                }
            }
        }
        self.check_extra_binaries(&row)
    }

    /// The extra executables: the list is well formed, and every EXECUTABLE file below the service folder is the service itself, directly
    /// in the folder of the module, or a listed name directly beside it (data files without an x bit are free: the catalog, the texts).
    fn check_extra_binaries(&self, row: &InstallRow) -> Result<(), SpecRefusal> {
        row.extra_binaries(&self.name, &self.extra_binaries)
            .map_err(SpecRefusal::ExtraBinary)?;
        let (Some(libexec), Some(name)) = (row.libexec, self.name.strip_prefix(row.prefix)) else {
            return Ok(());
        };
        let own = format!("{libexec}/{name}/");
        let mut seen = 0;
        for file in self.files.iter().filter(|f| f.bytes().is_some()) {
            let Some(rel) = file.dest().strip_prefix(&own) else {
                continue;
            };
            if file.mode() & 0o111 == 0 || rel == row.own {
                continue;
            }
            if rel.contains('/') || !self.extra_binaries.iter().any(|n| n == rel) {
                return Err(SpecRefusal::ExtraBinary(
                    ExtraBinaryRefusal::ListAndFilesDiffer,
                ));
            }
            seen += 1;
        }
        let service = format!("{own}{}", row.own);
        let listed_without_service =
            !self.extra_binaries.is_empty() && !self.files.iter().any(|f| f.dest() == service);
        if seen != self.extra_binaries.len() || listed_without_service {
            return Err(SpecRefusal::ExtraBinary(
                ExtraBinaryRefusal::ListAndFilesDiffer,
            ));
        }
        Ok(())
    }
}

impl PackageSpec {
    /// The capability prefixes: only a module has any, they are sorted and unique, and the package carries the declaration file with
    /// exactly their bytes (a file of that place without a list is refused too, so the file and the list can never differ).
    fn check_prefixes(&self) -> Result<(), SpecRefusal> {
        let place = namespaces_place(&self.name);
        let carried = self.files.iter().find(|f| f.dest() == place);
        if self.capability_prefixes.is_empty() {
            return if carried.is_some() {
                Err(SpecRefusal::BadPrefix)
            } else {
                Ok(())
            };
        }
        let in_order = self
            .capability_prefixes
            .windows(2)
            .all(|pair| pair[0] < pair[1]);
        let text = namespaces_text(&self.capability_prefixes);
        let same = carried.and_then(SpecFile::bytes) == Some(text.as_bytes());
        if self.kind != PackageKind::Module
            || self.capability_prefixes.len() > MAX_PREFIXES
            || !in_order
            || !same
        {
            return Err(SpecRefusal::BadPrefix);
        }
        Ok(())
    }
}
