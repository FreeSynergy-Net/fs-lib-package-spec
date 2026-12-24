//! Pattern: Value Object - The places a package may install into, and the links that may leave it.

/// The ONLY places a package may install into (an allow-list, as data, one place): a package installs as root, so anything not below one
/// of these is refused (`/etc/ld.so.preload`, `/etc/sudoers.d`, `/etc/cron.d`, `/etc/systemd`, `/usr/lib`, `/root`, `/boot`, `/var`, the
/// temporary, device and run places ...). The root itself is a folder of the system, never a part of a package.
pub const INSTALL_ROOTS: [InstallRoot; 7] = [
    InstallRoot::new(
        "/usr/bin",
        Some("fs-"),
        "the command links of the programs; only `fs-` names, so no tool of the system can be shadowed",
    ),
    InstallRoot::new(
        "/usr/libexec/freesynergy",
        None,
        "the module services, below our own folder",
    ),
    InstallRoot::new(
        "/usr/share/freesynergy",
        None,
        "our own data: programs, modules, frontends, themes, icons",
    ),
    InstallRoot::new(
        "/usr/share/licenses",
        None,
        "the license files of a package, one folder per package",
    ),
    InstallRoot::new(
        "/usr/share/applications",
        Some("net.freesynergy."),
        "the launcher entry of a program; only our own reverse-domain names",
    ),
    InstallRoot::new(
        "/usr/share/sounds",
        Some("freesynergy-"),
        "a sound set; only a folder named `freesynergy-<set>`",
    ),
    InstallRoot::new(
        "/etc/freesynergy",
        None,
        "our own configuration files, which an edit of the person survives",
    ),
];

/// One place a package may install into, with the reason it is on the list. NOT listed on purpose, and refused by a row: the rest of
/// `/usr/share` (`polkit-1/rules.d` holds code `polkitd` runs to grant root, `dbus-1` holds bus policy and root-activated services,
/// `bash-completion` is sourced into every shell, `X11` holds configuration).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstallRoot {
    /// The folder.
    pub path: &'static str,
    /// When given, the first part below the folder must start with this word.
    pub first_part_starts_with: Option<&'static str>,
    /// Why a package may fill it.
    pub reason: &'static str,
}

impl InstallRoot {
    const fn new(
        path: &'static str,
        first_part_starts_with: Option<&'static str>,
        reason: &'static str,
    ) -> Self {
        Self {
            path,
            first_part_starts_with,
            reason,
        }
    }

    /// Whether `place` is a part of a package that may lie here: below the folder, and its first part has the word asked for.
    pub(crate) fn takes(&self, place: &str) -> bool {
        let Some(rest) = place
            .strip_prefix(self.path)
            .and_then(|r| r.strip_prefix('/'))
        else {
            return false;
        };
        self.first_part_starts_with
            .is_none_or(|word| rest.starts_with(word))
    }
}

/// The links that may point OUT of the package's own files: written out here, one place. A command link `/usr/bin/<command>` points at
/// the starter, which another package owns.
pub const EXTERNAL_LINK_TARGETS: [&str; 1] = ["/usr/bin/fs-starter"];
