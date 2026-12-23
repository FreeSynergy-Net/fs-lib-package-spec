//! The description of ONE package, shared by the writers of the package file formats.
//!
//! Pattern: Value Object (the spec) and Strategy (one trait, [`PackageFormat`]: the container a finished [`PackageSpec`] is written
//! into). The spec says WHAT is in the package (files, links, relations, what it replaces); a format only decides the FILE. This
//! crate holds data and one trait: no file format, no signing (signing is the release step), no network, no file read.
//!
//! Written with AI help (Claude Sonnet 5.5). Moved out of `fs-blueprint` (`rpm_spec.rs`, `package_format.rs`) as the first step of
//! the restructuring wave; the old name `RpmSpec` is retired.

use std::path::{Path, PathBuf};

/// A file or a folder of the package, with its place on the target system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecFile {
    /// The absolute place on the target system.
    pub dest: String,
    /// The content; `None` makes a folder.
    pub bytes: Option<Vec<u8>>,
    /// The permission bits.
    pub mode: u16,
    /// A configuration file: an edit of the user is kept on update.
    pub config: bool,
}

/// A symbolic link of the package: `dest` points at `target` (a target without `/` lies beside the link).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The place of the link.
    pub dest: String,
    /// What it points at.
    pub target: String,
}

/// How a package depends on another: `Requires` (must be there) or `Recommends` (installed by default, may be left out).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReqKind {
    /// Must be there.
    #[default]
    Requires,
    /// Installed by default, may be left out.
    Recommends,
}

/// A dependency entry: a name, and `>= version` when a version is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Req {
    /// The name of the other package.
    pub name: String,
    /// The lowest version that is enough.
    pub at_least: Option<String>,
    /// Required or recommended.
    pub kind: ReqKind,
}

/// One replaced older package: its name, the first version NOT replaced and the kind of its MSI (`app`, `module`, `data`; `None` =
/// the kind of the new package; the other formats ignore it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obsolete {
    /// The name of the older package.
    pub name: String,
    /// The first version that is NOT replaced.
    pub below: String,
    /// The kind of its MSI.
    pub kind: Option<String>,
}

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
    /// Seconds since 1970 for a reproducible package (`SOURCE_DATE_EPOCH`); `None` = now.
    pub source_date: Option<u32>,
}

/// Pattern: Strategy - writes the package described by a [`PackageSpec`] as one file of a container format.
pub trait PackageFormat {
    /// The word of the format as the command line and the messages say it (`rpm`, `deb`).
    fn word(&self) -> &'static str;

    /// Writes the package into `dir` (made when missing) and returns the path of the file. Never signs.
    ///
    /// # Errors
    /// A text when a value is not allowed in the format or the file cannot be written.
    fn write_into(&self, spec: &PackageSpec, dir: &Path) -> Result<PathBuf, String>;
}
