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

mod checked;
mod extra;
mod file;
mod format_char;
mod layout;
mod owned;
mod place;
mod prefix;
mod refusal;
mod relation;
mod roots;
mod spec;
mod text;

pub use checked::CheckedSpec;
pub use extra::{EXTRA_BINARY_MAX_LEN, ExtraBinaryRefusal, MAX_EXTRA_BINARIES};
pub use file::{Link, SpecFile};
pub use format_char::is_format_character;
pub use layout::{
    COMPONENTS_SHARE, FORMATS_SHARE, FRONTENDS_SHARE, Folder, Inside, InstallRow, KERNEL_LIBEXEC,
    KERNEL_SHARE, MODULES_LIBEXEC, MODULES_SHARE, NoInstallRow, OPERATORS_SHARE, PROGRAMS_SHARE,
    THEMES_SHARE,
};
pub use owned::{FOREIGN_FS_NAMES, LEGACY_NAMES, OWNED_PREFIX};
pub use prefix::{
    CapabilityPrefix, MAX_PREFIXES, NAMESPACES_FILE, PREFIX_MAX_LEN, namespaces_place,
    namespaces_text,
};
pub use refusal::SpecRefusal;
pub use relation::{Obsolete, PackageKind, Req, ReqKind};
pub use roots::{EXTERNAL_LINK_TARGETS, INSTALL_ROOTS, InstallRoot};
pub use spec::PackageSpec;
