//! Pattern: Value Object - Why a description or a part of it was refused.

use std::fmt;

/// Why a description or a part of it was refused. Nothing is built from a refused part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpecRefusal {
    /// The place is not an absolute path of plain parts (empty part, `.`, `..`, NUL, too long).
    BadPlace,
    /// The place is not below one of the [`INSTALL_ROOTS`].
    ForbiddenPlace,
    /// The mode has a setuid, setgid or sticky bit, or can be written by the group or others, or is more than the permission bits.
    BadMode,
    /// A link target is not a relative path of plain parts (it climbs, is absolute, empty, or has NUL).
    BadLinkTarget,
    /// A link leads out of the package's own files and is not on the written-out list.
    LinkLeavesThePackage,
    /// Two parts claim the same place, or a part lies below a file or a link of the package.
    Clash,
    /// The package, or a name it provides, obsoletes or conflicts with, is not one of ours: a package may not take over, remove or
    /// shadow a package of the system.
    NotOurName,
    /// A name, version, release, architecture or relation word holds a character or a length the formats cannot carry safely.
    BadWord,
    /// The summary, license, URL or description holds a control character, a line break where only one line is allowed, a character a
    /// writer would have to guard, or is longer than its bound.
    BadText,
    /// A capability prefix is not a lowercase word of 1 to 24 characters, there are more than eight, they are not sorted and unique, a
    /// package that is not a module declares one, or the declaration file is missing, differs from the list, or exists without one.
    BadPrefix,
    /// The kind of the package has no install row (a library, a tool): it is never an end-user package.
    NoInstallRow,
    /// A part lies outside the folders of the row of the package's own kind (a theme shipping a module service, a data package shipping
    /// a command link ...).
    OutsideKindFolders,
    /// The extra executables of a module or kernel package are refused (see [`ExtraBinaryRefusal`]).
    ExtraBinary(crate::layout::ExtraBinaryRefusal),
}

impl fmt::Display for SpecRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadPlace => "the place is not an absolute path of plain parts",
            Self::ForbiddenPlace => {
                "a package never installs into a temporary, device, run or kernel-view place"
            }
            Self::BadMode => {
                "the mode must hold only the permission bits and be writable by the owner alone"
            }
            Self::BadLinkTarget => "a link target must be a relative path of plain parts",
            Self::LinkLeavesThePackage => {
                "a link must point at a file of the package (or one on the written-out list)"
            }
            Self::Clash => "two parts claim the same place",
            Self::BadWord => {
                "a name, version or relation word holds a character or length that is not allowed"
            }
            Self::NotOurName => {
                "the package and the names it provides, obsoletes or conflicts with must be ours (fs-...) or on the written-out list"
            }
            Self::BadText => {
                "the summary, license, URL or description holds a control character, a line break, a character or a length that is not allowed"
            }
            Self::NoInstallRow => "the kind of this package has no install row: it is never an end-user package",
            Self::ExtraBinary(_) => "the extra executables of the package are refused: names start with the stem of the package, at most four, and the list and the files of the service folder must match both ways",
            Self::OutsideKindFolders => "a part lies outside the folders of the install row of the package's kind",
            Self::BadPrefix => {
                "the capability prefixes must be sorted lowercase words, at most eight, only for a module, and match the namespaces.toml of the package"
            }
        })
    }
}

impl std::error::Error for SpecRefusal {}
