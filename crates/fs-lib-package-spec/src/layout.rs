//! Pattern: Strategy as ONE table - where the files of each kind of package lie. The writers (rpm, deb, msi) read these rows; none of them
//! keeps a list of kinds of its own.
//!
//! One row per kind, as data: the folder of the shared files, the folder of the service, whether the package gets a command link and a
//! launcher entry, and the file that is the program itself. A kind WITHOUT a row is refused with a named reason, never given a default
//! row: a library is linked at build and a tool runs in CI, so neither is an end-user package.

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

/// The place of the files of one kind of package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstallRow {
    /// The folder of the shared files; `None` where the entries of the package carry their whole place (a theme).
    pub share: Option<&'static str>,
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
    libexec: None,
    own: "",
    command_and_launcher: true,
    inner_from_name: false,
    licence_dir: false,
};

const SERVICE: InstallRow = InstallRow {
    share: Some(MODULES_SHARE),
    libexec: Some(MODULES_LIBEXEC),
    own: "service",
    command_and_launcher: false,
    inner_from_name: true,
    licence_dir: false,
};

const fn data(share: &'static str) -> InstallRow {
    InstallRow {
        share: Some(share),
        libexec: None,
        own: "",
        command_and_launcher: false,
        inner_from_name: false,
        licence_dir: true,
    }
}

const THEME: InstallRow = InstallRow {
    share: None,
    libexec: None,
    own: "",
    command_and_launcher: false,
    inner_from_name: false,
    licence_dir: true,
};

impl PackageKind {
    /// The install row of the kind: the one place that says where its files lie.
    ///
    /// # Errors
    /// [`NoInstallRow`] for a library, a tool and any kind added later that has no row yet: refused, never given a default row.
    pub fn install_row(self) -> Result<InstallRow, NoInstallRow> {
        match self {
            Self::Program => Ok(PROGRAM),
            // a kernel package (the starter, the object host) is a service like a module
            Self::Module | Self::Kernel => Ok(SERVICE),
            Self::Operator => Ok(data(OPERATORS_SHARE)),
            Self::Format => Ok(data(FORMATS_SHARE)),
            Self::Component => Ok(data(COMPONENTS_SHARE)),
            Self::Theme => Ok(THEME),
            Self::Library => Err(NoInstallRow {
                kind: self,
                reason: "a library is linked at build, it is never an end-user package",
            }),
            Self::Tool => Err(NoInstallRow {
                kind: self,
                reason: "a tool runs in CI, it is never an end-user package",
            }),
            #[allow(unreachable_patterns)]
            _ => Err(NoInstallRow {
                kind: self,
                reason: "this kind has no install row yet",
            }),
        }
    }
}
