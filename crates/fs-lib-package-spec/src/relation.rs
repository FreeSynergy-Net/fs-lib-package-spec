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

/// The nine kinds of package (a closed set): what a package is, and what an older package was, so a format that names it by kind can
/// find it. One type for the kind of a package and for the kind of a replaced one. The catalog word `service` is NOT one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackageKind {
    /// A program: description, manifest, texts, packaging; no code of its own.
    Program,
    /// A module (it carries code).
    Module,
    /// An operator (a container of objects that decides).
    Operator,
    /// A library. An interim kind: a library names its future home and moves there. It is linked at build, never installed (no install row).
    Library,
    /// A format (reads and writes one foreign format).
    Format,
    /// A component of the display.
    Component,
    /// A theme.
    Theme,
    /// A kernel part.
    Kernel,
    /// A tool. An interim kind: modules are the tools, so a tool names the module it becomes. It runs in CI, never installed (no install row).
    Tool,
}

impl PackageKind {
    /// Every kind, in the order of the enum.
    pub const ALL: [Self; 9] = [
        Self::Program,
        Self::Module,
        Self::Operator,
        Self::Library,
        Self::Format,
        Self::Component,
        Self::Theme,
        Self::Kernel,
        Self::Tool,
    ];

    /// The word of the kind (`program`, `module`, `operator`, `library`, `format`, `component`, `theme`, `kernel`, `tool`).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Program => "program",
            Self::Module => "module",
            Self::Operator => "operator",
            Self::Library => "library",
            Self::Format => "format",
            Self::Component => "component",
            Self::Theme => "theme",
            Self::Kernel => "kernel",
            Self::Tool => "tool",
        }
    }

    /// The kind of a word; `None` for any other (there is no alias for an older word).
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.word() == word)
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
