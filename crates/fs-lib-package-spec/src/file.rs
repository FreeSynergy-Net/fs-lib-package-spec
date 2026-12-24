//! Pattern: Value Object - One file or folder of a package, and one symbolic link.

use crate::place::{PLACE_MAX, place_parts, plain_mode, unsafe_in_name};
use crate::refusal::SpecRefusal;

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
    /// The target is an absolute place of the package itself (a kernel package's command link into its own service folder).
    absolute: bool,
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
            absolute: false,
        })
    }

    /// A link whose target is an ABSOLUTE place: only one below the module service folder (`/usr/libexec/freesynergy/modules/<m>/<file>`),
    /// the command link of a kernel package into its own service folder. `PackageSpec::check` still requires that the target is a file
    /// of the package itself and that the kind's row takes the link.
    ///
    /// # Errors
    /// [`SpecRefusal`] for a place the floor refuses, or a target that is not a plain place below the module service folder.
    pub fn into_service_folder(dest: &str, target: &str) -> Result<Self, SpecRefusal> {
        place_parts(dest)?;
        place_parts(target).map_err(|_| SpecRefusal::BadLinkTarget)?;
        let below = target
            .strip_prefix(crate::layout::MODULES_LIBEXEC)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|rest| rest.contains('/'));
        if !below {
            return Err(SpecRefusal::BadLinkTarget);
        }
        Ok(Self {
            dest: dest.to_owned(),
            target: target.to_owned(),
            absolute: true,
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
    pub(crate) fn resolved(&self) -> String {
        if self.absolute {
            return self.target.clone();
        }
        let folder = self.dest.rsplit_once('/').map_or("", |(f, _)| f);
        format!("{folder}/{}", self.target)
    }
}
