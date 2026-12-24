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
/// The shared files of the kernel packages (their own folder: a kernel part and a module of the same name never meet).
pub const KERNEL_SHARE: &str = "/usr/share/freesynergy/kernel";
/// The folder of the kernel services.
pub const KERNEL_LIBEXEC: &str = "/usr/libexec/freesynergy/kernel";
/// The folder of the frontends of the programs.
pub const FRONTENDS_SHARE: &str = "/usr/share/freesynergy/frontends";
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
    /// A folder named like the package (`programs/<name>/...` for the package `fs-<name>`, `modules/<name>/...` for `fs-module-<name>`:
    /// the row's `prefix` is taken off the package name): two packages can never meet in the shared folder.
    OwnName,
    /// Like `OwnName`, and also the one file `<name>.metainfo.xml` directly in the shared folder (the self-description of a module).
    OwnNameWithMetainfo,
    /// A folder named exactly like the package (`licenses/<package>/...`).
    PackageName,
    /// One folder level of its own, any name (`frontends/<program>/...`: the folder is the name of the PROGRAM the frontend belongs to,
    /// which the package name does not give; the installer refuses a place another installed package owns).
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
    /// What the package name starts with for this kind (`fs-` for a program, `fs-module-` for a module ...): the rest is the name of the
    /// folder of the package below a shared folder.
    pub prefix: &'static str,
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
    prefix: "fs-",
    share: Some(PROGRAMS_SHARE),
    folders: &[
        folder(PROGRAMS_SHARE, Inside::OwnName),
        folder(FRONTENDS_SHARE, Inside::OwnFolder),
        folder(LAUNCHERS, Inside::Free),
        folder(LICENSES, Inside::PackageName),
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
    folder(MODULES_SHARE, Inside::OwnNameWithMetainfo),
    folder(MODULES_LIBEXEC, Inside::OwnName),
    folder(LICENSES, Inside::PackageName),
    folder(CONFIG, Inside::Free),
];

const MODULE: InstallRow = InstallRow {
    prefix: "fs-module-",
    share: Some(MODULES_SHARE),
    folders: SERVICE_FOLDERS,
    link_folders: &[],
    libexec: Some(MODULES_LIBEXEC),
    own: "service",
    command_and_launcher: false,
    inner_from_name: true,
    licence_dir: false,
};

/// A kernel package (the starter, the object host) is a service like a module in a folder of its own (`kernel/<name>/`, so a kernel
/// part and a module with the same name never meet), and may also put LINKS (never a file) into `/usr/bin`,
/// each named like the package and pointing into its own libexec folder (see `PackageSpec::check`).
const KERNEL: InstallRow = InstallRow {
    prefix: "fs-kernel-",
    share: Some(KERNEL_SHARE),
    folders: &[
        folder(KERNEL_SHARE, Inside::OwnNameWithMetainfo),
        folder(KERNEL_LIBEXEC, Inside::OwnName),
        folder(LICENSES, Inside::PackageName),
        folder(CONFIG, Inside::Free),
    ],
    link_folders: &[folder(COMMAND_LINKS, Inside::Free)],
    libexec: Some(KERNEL_LIBEXEC),
    ..MODULE
};

const fn data(prefix: &'static str, share: &'static str, folders: &'static [Folder]) -> InstallRow {
    InstallRow {
        prefix,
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
    "fs-operator-",
    OPERATORS_SHARE,
    &[
        folder(OPERATORS_SHARE, Inside::OwnName),
        folder(LICENSES, Inside::PackageName),
    ],
);
const FORMAT: InstallRow = data(
    "fs-format-",
    FORMATS_SHARE,
    &[
        folder(FORMATS_SHARE, Inside::OwnName),
        folder(LICENSES, Inside::PackageName),
    ],
);
const COMPONENT: InstallRow = data(
    "fs-component-",
    COMPONENTS_SHARE,
    &[
        folder(COMPONENTS_SHARE, Inside::OwnName),
        folder(LICENSES, Inside::PackageName),
    ],
);
const THEME: InstallRow = data(
    "fs-theme-",
    THEMES_SHARE,
    &[
        folder(THEMES_SHARE, Inside::OwnName),
        folder(SOUNDS, Inside::Free),
        folder(LICENSES, Inside::PackageName),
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

/// Whether `rest` is the folder `name` itself (a folder entry) or lies below it.
fn below(rest: &str, name: &str, is_dir: bool) -> bool {
    rest == name && is_dir
        || rest
            .strip_prefix(name)
            .and_then(|below| below.strip_prefix('/'))
            .is_some_and(|below| !below.is_empty())
}

fn inside(row: &InstallRow, folder: &Folder, package: &str, place: &str, is_dir: bool) -> bool {
    let Some(rest) = place
        .strip_prefix(folder.path)
        .and_then(|rest| rest.strip_prefix('/'))
    else {
        return false;
    };
    match folder.inside {
        Inside::Free => !rest.is_empty(),
        // the folder of the package itself may be a folder entry; anything else lies below it
        Inside::OwnName => package
            .strip_prefix(row.prefix)
            .filter(|name| !name.is_empty())
            .is_some_and(|name| below(rest, name, is_dir)),
        Inside::OwnNameWithMetainfo => package
            .strip_prefix(row.prefix)
            .filter(|name| !name.is_empty())
            .is_some_and(|name| {
                below(rest, name, is_dir) || (!is_dir && rest == format!("{name}.metainfo.xml"))
            }),
        Inside::PackageName => below(rest, package, is_dir),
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
            .any(|f| inside(self, f, package, place, is_dir))
    }

    /// Whether a LINK of the package may lie at `place`: where a part may lie, or in a `link_folders` folder (`/usr/bin`: the command
    /// links). A file never lies in a link folder.
    #[must_use]
    pub fn takes_link(&self, package: &str, place: &str) -> bool {
        self.takes(package, place, false)
            || self
                .link_folders
                .iter()
                .any(|f| inside(self, f, package, place, false))
    }
}
