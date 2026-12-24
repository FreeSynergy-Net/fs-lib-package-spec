//! Pattern: Value Object - How a package relates to other packages: requires, replaces, and the kind of a package.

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

/// The kinds of release package (a closed set): what an older package was, so a format that names it by kind can find it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackageKind {
    /// A program binary.
    App,
    /// A module with its service.
    Module,
    /// A data package of a program.
    Data,
    /// A frontend of a program.
    Frontend,
    /// A resource set (theme, icons, sounds, flows).
    Set,
}

impl PackageKind {
    /// The word of the kind (`app`, `module`, `data`, `frontend`, `set`).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Module => "module",
            Self::Data => "data",
            Self::Frontend => "frontend",
            Self::Set => "set",
        }
    }

    /// The kind of a word; `None` for any other.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [
            Self::App,
            Self::Module,
            Self::Data,
            Self::Frontend,
            Self::Set,
        ]
        .into_iter()
        .find(|k| k.word() == word)
    }
}

/// One replaced older package: its name, the first version NOT replaced and its kind (`None` = the kind of the new package; the formats
/// that do not name a package by kind ignore it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obsolete {
    /// The name of the older package.
    pub name: String,
    /// The first version that is NOT replaced.
    pub below: String,
    /// Its kind.
    pub kind: Option<PackageKind>,
}
