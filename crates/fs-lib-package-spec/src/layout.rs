//! Pattern: Strategy as ONE table - where the files of each kind of package lie. The writers (rpm, deb, msi) read these rows; none of them
//! keeps a list of kinds of its own.
//!
//! One row per kind, as data: the folders a part may lie in (and how deep, and in whose folder), the folder of the service, whether the
//! package gets a launcher entry, and the file that is the program itself. A kind WITHOUT a row is refused with a named reason, never
//! given a default row: a library is linked at build and a tool runs in CI, so neither is an end-user package. The rows are a RULE:
//! [`InstallRow::takes`] is what `PackageSpec::check` calls for every file, folder and link.

use crate::relation::PackageKind;

/// The folder of the shared files of a program.
pub const PROGRAMS_SHARE: &str = "/usr/share/freesynergy/programs";
/// The folder of the shared files of the modules.
pub const MODULES_SHARE: &str = "/usr/share/freesynergy/modules";
/// The folder of the module services.
pub const MODULES_LIBEXEC: &str = "/usr/libexec/freesynergy/modules";
/// The folder of the operators (signed data).
pub const OPERATORS_SHARE: &str = "/usr/share/freesynergy/operators";
/// The folder of the formats (signed data; the Rust checker of a format is linked into its users, not installed).
pub const FORMATS_SHARE: &str = "/usr/share/freesynergy/formats";
/// The folder of the components (signed data).
pub const COMPONENTS_SHARE: &str = "/usr/share/freesynergy/components";
/// The folder of the themes (signed data).
pub const THEMES_SHARE: &str = "/usr/share/freesynergy/themes";

const LICENSES: &str = "/usr/share/licenses";
const COMMAND_LINKS: &str = "/usr/bin";
const LAUNCHERS: &str = "/usr/share/applications";
const CONFIG: &str = "/etc/freesynergy";
const SOUNDS: &str = "/usr/share/sounds";

/// Whose folder a part has to lie in, below a shared folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inside {
    /// A folder named like the package (`programs/<package>/...`): two packages can never meet in the shared folder.
    OwnName,
    /// One folder level of its own, any name (`modules/<module>/...` below the service folder: the writer checks that the name is the
    /// module name of the build, the installer refuses a place another installed package owns).
    OwnFolder,
    /// Anywhere strictly below (a launcher entry, a sound set, a configuration file: their names are checked by the install roots).
    Free,
}

/// One folder a package of a kind may put a part into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Folder {
    /// The folder.
    pub path: &'static str,
    /// Whose folder a part has to lie in below it.
    pub inside: Inside,
}

const fn folder(path: &'static str, inside: Inside) -> Folder {
    Folder { path, inside }
}

/// The place of the files of one kind of package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstallRow {
    /// The folder of the shared files.
    pub share: Option<&'static str>,
    /// EVERY folder a package of this kind may put a file or a folder into; a part anywhere else is refused.
    pub folders: &'static [Folder],
    /// The folders a package of this kind may put LINKS into besides its `folders` (the command links in `/usr/bin`; never a file there).
    pub link_folders: &'static [Folder],
    /// The folder of the service binary; `None` for a package without a service.
    pub libexec: Option<&'static str>,
    /// The file of the folder that is the program itself (`service`); empty for none.
    pub own: &'static str,
    /// The package gets an `fs-` command link in `/usr/bin` and a launcher entry.
    pub command_and_launcher: bool,
    /// The folder of the package takes its name from the module name given at build, not from the package name.
    pub inner_from_name: bool,
    /// The licence files lie in `licenses/<package>/` (several packages share the folder of one program).
    pub licence_dir: bool,
}

/// Why a kind has no install row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoInstallRow {
    /// The kind that has none.
    pub kind: PackageKind,
    /// The reason, in words.
    pub reason: &'static str,
}

const PROGRAM: InstallRow = InstallRow {
    share: Some(PROGRAMS_SHARE),
    folders: &[
        folder(PROGRAMS_SHARE, Inside::OwnName),
        folder(LAUNCHERS, Inside::Free),
        folder(LICENSES, Inside::OwnName),
        folder(CONFIG, Inside::Free),
    ],
    link_folders: &[folder(COMMAND_LINKS, Inside::Free)],
    libexec: None,
    own: "",
    command_and_launcher: true,
    inner_from_name: false,
    licence_dir: false,
};

const SERVICE_FOLDERS: &[Folder] = &[
    folder(MODULES_SHARE, Inside::OwnName),
    folder(MODULES_LIBEXEC, Inside::OwnFolder),
    folder(LICENSES, Inside::OwnName),
    folder(CONFIG, Inside::Free),
];

const MODULE: InstallRow = InstallRow {
    share: Some(MODULES_SHARE),
    folders: SERVICE_FOLDERS,
    link_folders: &[],
    libexec: Some(MODULES_LIBEXEC),
    own: "service",
    command_and_launcher: false,
    inner_from_name: true,
    licence_dir: false,
};

/// A kernel package (the starter, the object host) is a service like a module, and may also put LINKS (never a file) into `/usr/bin`,
/// each named like the package and pointing into its own libexec folder (see `PackageSpec::check`).
const KERNEL: InstallRow = InstallRow {
    link_folders: &[folder(COMMAND_LINKS, Inside::Free)],
    ..MODULE
};

const fn data(share: &'static str, folders: &'static [Folder]) -> InstallRow {
    InstallRow {
        share: Some(share),
        folders,
        link_folders: &[],
        libexec: None,
        own: "",
        command_and_launcher: false,
        inner_from_name: false,
        licence_dir: true,
    }
}

const OPERATOR: InstallRow = data(
    OPERATORS_SHARE,
    &[
        folder(OPERATORS_SHARE, Inside::OwnName),
        folder(LICENSES, Inside::OwnName),
    ],
);
const FORMAT: InstallRow = data(
    FORMATS_SHARE,
    &[
        folder(FORMATS_SHARE, Inside::OwnName),
        folder(LICENSES, Inside::OwnName),
    ],
);
const COMPONENT: InstallRow = data(
    COMPONENTS_SHARE,
    &[
        folder(COMPONENTS_SHARE, Inside::OwnName),
        folder(LICENSES, Inside::OwnName),
    ],
);
const THEME: InstallRow = data(
    THEMES_SHARE,
    &[
        folder(THEMES_SHARE, Inside::OwnName),
        folder(SOUNDS, Inside::Free),
        folder(LICENSES, Inside::OwnName),
    ],
);

impl PackageKind {
    /// The install row of the kind: the one place that says where its files lie.
    ///
    /// # Errors
    /// [`NoInstallRow`] for a library and a tool: refused, never given a default row. There is no catch-all arm: a new kind forces a
    /// row decision at compile time.
    pub fn install_row(self) -> Result<InstallRow, NoInstallRow> {
        match self {
            Self::Program => Ok(PROGRAM),
            Self::Module => Ok(MODULE),
            Self::Kernel => Ok(KERNEL),
            Self::Operator => Ok(OPERATOR),
            Self::Format => Ok(FORMAT),
            Self::Component => Ok(COMPONENT),
            Self::Theme => Ok(THEME),
            Self::Library => Err(NoInstallRow {
                kind: self,
                reason: "a library is linked at build, it is never an end-user package",
            }),
            Self::Tool => Err(NoInstallRow {
                kind: self,
                reason: "a tool runs in CI, it is never an end-user package",
            }),
        }
    }
}

fn inside(folder: &Folder, package: &str, place: &str, is_dir: bool) -> bool {
    let Some(rest) = place
        .strip_prefix(folder.path)
        .and_then(|rest| rest.strip_prefix('/'))
    else {
        return false;
    };
    match folder.inside {
        Inside::Free => !rest.is_empty(),
        // the folder of the package itself may be a folder entry; anything else lies below it
        Inside::OwnName => {
            rest == package && is_dir
                || rest
                    .strip_prefix(package)
                    .and_then(|below| below.strip_prefix('/'))
                    .is_some_and(|below| !below.is_empty())
        }
        Inside::OwnFolder => match rest.split_once('/') {
            Some((own, below)) => !own.is_empty() && !below.is_empty(),
            None => is_dir && !rest.is_empty(),
        },
    }
}

impl InstallRow {
    /// Whether a FILE or a FOLDER (`is_dir`) of the package called `package` may lie at `place`: strictly below one of the `folders` of the row, and
    /// there inside the folder the row asks for (the package's own name, or one folder of its own).
    #[must_use]
    pub fn takes(&self, package: &str, place: &str, is_dir: bool) -> bool {
        self.folders
            .iter()
            .any(|f| inside(f, package, place, is_dir))
    }

    /// Whether a LINK of the package may lie at `place`: where a part may lie, or in a `link_folders` folder (`/usr/bin`: the command
    /// links). A file never lies in a link folder.
    #[must_use]
    pub fn takes_link(&self, package: &str, place: &str) -> bool {
        self.takes(package, place, false)
            || self
                .link_folders
                .iter()
                .any(|f| inside(f, package, place, false))
    }
}

/// The most extra executables one package may carry beside its service.
pub const MAX_EXTRA_BINARIES: usize = 4;

/// The longest name of an extra binary.
pub const EXTRA_BINARY_MAX_LEN: usize = 48;

/// Why the extra executables of a package are refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtraBinaryRefusal {
    /// The row has no service (only the module and kernel service rows may carry extra binaries).
    NotAllowed,
    /// The package name is not `fs-module-<x>` or `fs-kernel-<x>`, so it has no stem.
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

/// The stem of a package: `fs-module-capture` and `fs-kernel-capture` give `fs-capture`.
fn stem(package: &str) -> Option<String> {
    package
        .strip_prefix("fs-module-")
        .or_else(|| package.strip_prefix("fs-kernel-"))
        .filter(|rest| !rest.is_empty())
        .map(|rest| format!("fs-{rest}"))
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
        let stem = stem(package).ok_or(ExtraBinaryRefusal::NoStem)?;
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
