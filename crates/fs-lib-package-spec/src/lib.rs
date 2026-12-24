//! The description of ONE package, shared by the writers of the package file formats.
//!
//! Pattern: Value Object (parse, don't validate). The spec says WHAT is in the package (files, links, relations, what it replaces);
//! a format crate only decides the FILE. This crate holds the description only: no writer, no signing (signing is the release step), no
//! install logic, no network, no file read. A file or link is built through a constructor that refuses what a package must never do
//! (setuid and writable modes, a place outside plain absolute paths, a temporary/device/run place, a link that climbs). There is no
//! scriptlet field: adding one needs a security entry for this crate first.
//!
//! Written with AI help (Claude Sonnet 5.5). Moved out of `fs-blueprint` (`rpm_spec.rs`, `package_format.rs`) as the first step of
//! the restructuring wave; the old name `RpmSpec` is retired.

use std::fmt;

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
    fn takes(&self, place: &str) -> bool {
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

/// The longest place or name this description accepts.
const PLACE_MAX: usize = 1024;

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
        })
    }
}

impl std::error::Error for SpecRefusal {}

/// The parts of an absolute place, or why it is refused.
fn place_parts(place: &str) -> Result<Vec<&str>, SpecRefusal> {
    let Some(rest) = place.strip_prefix('/') else {
        return Err(SpecRefusal::BadPlace);
    };
    if place.len() > PLACE_MAX || rest.is_empty() || place.chars().any(unsafe_in_name) {
        return Err(SpecRefusal::BadPlace);
    }
    let parts: Vec<&str> = rest.split('/').collect();
    if parts
        .iter()
        .any(|p| p.is_empty() || *p == "." || *p == "..")
    {
        return Err(SpecRefusal::BadPlace);
    }
    if !INSTALL_ROOTS.iter().any(|root| root.takes(place)) {
        return Err(SpecRefusal::ForbiddenPlace);
    }
    Ok(parts)
}

/// Only the permission bits, and nothing a group or others can write. Setuid, setgid and sticky are refused: a package installs as root.
fn plain_mode(mode: u16) -> Result<u16, SpecRefusal> {
    if mode & 0o7000 != 0 || mode & 0o022 != 0 || mode > 0o777 {
        Err(SpecRefusal::BadMode)
    } else {
        Ok(mode)
    }
}

/// A regular file or a folder of the package, with its place on the target system. Owner and group are root (there is no field for a
/// free name). Only regular files, folders and symbolic links exist here: no device node, no fifo, no hard link can be described.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecFile {
    dest: String,
    bytes: Option<Vec<u8>>,
    mode: u16,
    config: bool,
}

impl SpecFile {
    /// A regular file.
    ///
    /// # Errors
    /// [`SpecRefusal`] for a place or a mode the floor refuses.
    pub fn file(dest: &str, bytes: Vec<u8>, mode: u16, config: bool) -> Result<Self, SpecRefusal> {
        place_parts(dest)?;
        Ok(Self {
            dest: dest.to_owned(),
            bytes: Some(bytes),
            mode: plain_mode(mode)?,
            config,
        })
    }

    /// A folder.
    ///
    /// # Errors
    /// [`SpecRefusal`] for a place or a mode the floor refuses.
    pub fn dir(dest: &str, mode: u16) -> Result<Self, SpecRefusal> {
        place_parts(dest)?;
        Ok(Self {
            dest: dest.to_owned(),
            bytes: None,
            mode: plain_mode(mode)?,
            config: false,
        })
    }

    /// The place on the target system.
    #[must_use]
    pub fn dest(&self) -> &str {
        &self.dest
    }

    /// The content; `None` for a folder.
    #[must_use]
    pub fn bytes(&self) -> Option<&[u8]> {
        self.bytes.as_deref()
    }

    /// The permission bits.
    #[must_use]
    pub fn mode(&self) -> u16 {
        self.mode
    }

    /// A configuration file: an edit of the user is kept on update.
    #[must_use]
    pub fn config(&self) -> bool {
        self.config
    }
}

/// A symbolic link of the package: `dest` points at `target`, a RELATIVE path of plain parts (a target without `/` lies beside the link).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    dest: String,
    target: String,
}

impl Link {
    /// A link.
    ///
    /// # Errors
    /// [`SpecRefusal`] for a place the floor refuses, or a target that is not a relative path of plain parts.
    pub fn new(dest: &str, target: &str) -> Result<Self, SpecRefusal> {
        place_parts(dest)?;
        let plain = !target.is_empty()
            && target.len() <= PLACE_MAX
            && !target.chars().any(unsafe_in_name)
            && !target.starts_with('/')
            && target
                .split('/')
                .all(|p| !p.is_empty() && p != "." && p != "..");
        if !plain {
            return Err(SpecRefusal::BadLinkTarget);
        }
        Ok(Self {
            dest: dest.to_owned(),
            target: target.to_owned(),
        })
    }

    /// The place of the link.
    #[must_use]
    pub fn dest(&self) -> &str {
        &self.dest
    }

    /// What it points at (relative).
    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    /// The absolute place the target resolves to (below the folder of the link).
    fn resolved(&self) -> String {
        let folder = self.dest.rsplit_once('/').map_or("", |(f, _)| f);
        format!("{folder}/{}", self.target)
    }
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

/// ONE word floor for every name, version, release, architecture and relation word of the description: 1 to 128 characters of
/// `A-Z a-z 0-9 + - . _ ~ :`, not starting with `-` or `.`. No space, no line break, no control character, no quote: a value that passes
/// is safe in a control file, a spec and an XML attribute alike, so no writer needs a guard of its own for it.
fn word(text: &str) -> Result<(), SpecRefusal> {
    let plain =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.' | '_' | '~' | ':');
    if text.is_empty()
        || text.len() > 128
        || text.starts_with(['-', '.'])
        || !text.chars().all(plain)
    {
        Err(SpecRefusal::BadWord)
    } else {
        Ok(())
    }
}

/// The bounds of the free texts: a summary, a license expression, a URL and a description.
const SUMMARY_MAX: usize = 200;
const LICENSE_MAX: usize = 128;
const URL_MAX: usize = 2048;
const DESCRIPTION_MAX: usize = 16 * 1024;

/// A text of ONE line: 1 to `max` characters, no control character at all (a line break or a tab included), so it cannot start a second
/// field in a control file, a header or an XML attribute.
fn one_line(text: &str, max: usize) -> Result<(), SpecRefusal> {
    if text.trim().is_empty() || text.len() > max || text.chars().any(hostile) {
        Err(SpecRefusal::BadText)
    } else {
        Ok(())
    }
}

/// The description: several lines, up to the bound; only the line break and the tab are allowed among the control characters.
fn many_lines(text: &str) -> Result<(), SpecRefusal> {
    let control = |c: char| hostile(c) && c != '\n' && c != '\t';
    if text.len() > DESCRIPTION_MAX || text.chars().any(control) {
        Err(SpecRefusal::BadText)
    } else {
        Ok(())
    }
}

/// A license expression (an SPDX expression such as `MIT OR Apache-2.0`): letters, digits, space and `. + - ( )`, one line.
fn license(text: &str) -> Result<(), SpecRefusal> {
    one_line(text, LICENSE_MAX)?;
    let plain =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '+' | '-' | '(' | ')');
    if text.chars().all(plain) {
        Ok(())
    } else {
        Err(SpecRefusal::BadText)
    }
}

/// An address: `http://` or `https://`, one line, no white space, no quote or angle bracket.
fn url(text: &str) -> Result<(), SpecRefusal> {
    one_line(text, URL_MAX)?;
    let scheme = text.starts_with("http://") || text.starts_with("https://");
    if scheme
        && !text
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '"' | '<' | '>'))
    {
        Ok(())
    } else {
        Err(SpecRefusal::BadText)
    }
}

impl PackageSpec {
    fn check_words(&self) -> Result<(), SpecRefusal> {
        one_line(&self.summary, SUMMARY_MAX)?;
        many_lines(&self.description)?;
        license(&self.license)?;
        if let Some(address) = &self.url {
            url(address)?;
        }
        for w in [&self.name, &self.arch, &self.version, &self.release] {
            word(w)?;
        }
        for r in &self.requires {
            word(&r.name)?;
            if let Some(v) = &r.at_least {
                word(v)?;
            }
        }
        for (name, version) in &self.provides {
            word(name)?;
            word(version)?;
        }
        for o in &self.obsoletes {
            word(&o.name)?;
            word(&o.below)?;
        }
        self.conflicts.iter().try_for_each(|c| word(c))?;
        self.check_ownership()
    }
}

/// A character that must not reach a header, a control file, a spec text or an XML attribute: every control character (a line break and a
/// tab included), and the invisible format characters that change how text is shown or break a line (the bidirectional marks and
/// overrides, the zero-width marks, the line and paragraph separators, the byte order mark).
fn hostile(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{2069}'
                | '\u{061C}'
                | '\u{FEFF}'
        )
}

/// A character a place or a link target must not hold: the hostile ones above, and the characters a text form of a package (an RPM
/// `%files` list, a conffiles list) reads as more than a name: `%`, the glob characters `* ? [ ] { }`, the quotes and the backslash.
fn unsafe_in_name(c: char) -> bool {
    hostile(c)
        || matches!(
            c,
            '%' | '*' | '?' | '[' | ']' | '{' | '}' | '"' | '\'' | '`' | '\\'
        )
}

/// The names a package may own, provide, obsolete or conflict with must start with this word: the package manager removes an obsoleted
/// package as root, so a signed package of ours must never be able to name a package of the system (`openssh-server`, `sudo`).
pub const OWNED_PREFIX: &str = "fs-";

/// The written-out list of names that are NOT `fs-` names and may still be provided, obsoleted or conflicted with, each with its reason.
/// A name is added here only with a security row.
pub const LEGACY_NAMES: [(&str, &str); 1] = [(
    "freesynergy-form-source",
    "the capability the forms host provides (`Provides: freesynergy-form-source = 2`), so a program can require the host's form source",
)];

fn ours(name: &str) -> Result<(), SpecRefusal> {
    if name.starts_with(OWNED_PREFIX) || LEGACY_NAMES.iter().any(|(legacy, _)| *legacy == name) {
        Ok(())
    } else {
        Err(SpecRefusal::NotOurName)
    }
}

impl PackageSpec {
    /// The package itself and everything it provides, obsoletes or conflicts with is ours (`requires` may name system packages).
    fn check_ownership(&self) -> Result<(), SpecRefusal> {
        ours(&self.name)?;
        for (name, _) in &self.provides {
            ours(name)?;
        }
        for o in &self.obsoletes {
            ours(&o.name)?;
        }
        self.conflicts.iter().try_for_each(|c| ours(c))
    }
}
