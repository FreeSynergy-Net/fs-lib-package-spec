//! Pattern: Value Object (parse, don't validate) - The capability prefixes a module package DECLARES (ruling of pair 1, 24.12.2026).
//!
//! A module's commands have capability words (`source.add`); the module declares the prefixes (`source`) it owns. The declaration is ONE
//! plain data file in the package payload, so the package signature covers it and every writer carries it the same way. This crate checks
//! the SHAPE only: it holds no list of reserved words (the reserved kernel prefixes live only in `fs-kernel-interfaces`; the installer
//! checks them and the claims of other publishers, because only it knows the signer and the installed modules).

use crate::refusal::SpecRefusal;

/// The most prefixes one package may declare.
pub const MAX_PREFIXES: usize = 8;
/// The longest prefix, in characters.
pub const PREFIX_MAX_LEN: usize = 24;
/// The file name of the declaration, below the share folder of the module.
pub const NAMESPACES_FILE: &str = "namespaces.toml";

/// One declared capability prefix: a lowercase word `[a-z][a-z0-9-]*`, 1 to [`PREFIX_MAX_LEN`] characters, no dot, no `-` last, no `--`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CapabilityPrefix(String);

impl CapabilityPrefix {
    /// The prefix `word`.
    ///
    /// # Errors
    /// [`SpecRefusal::BadPrefix`]: empty, too long, a dot, an uppercase letter, a digit or `-` first, a `-` last or a `--`, or any other character (ASCII only, so
    /// no invisible character can be in it).
    pub fn new(word: &str) -> Result<Self, SpecRefusal> {
        let bytes = word.as_bytes();
        let shaped = (1..=PREFIX_MAX_LEN).contains(&bytes.len())
            && bytes[0].is_ascii_lowercase()
            && !word.ends_with('-')
            && !word.contains("--")
            && bytes
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-');
        if shaped {
            Ok(Self(word.to_string()))
        } else {
            Err(SpecRefusal::BadPrefix)
        }
    }

    /// The word.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The place of the declaration of the module package `package` (`fs-module-capture` declares in the folder `capture`, the module
/// name; a package name without the module word keeps its whole name and is refused by the kind rule).
#[must_use]
pub fn namespaces_place(package: &str) -> String {
    let name = package.strip_prefix("fs-module-").unwrap_or(package);
    format!("/usr/share/freesynergy/modules/{name}/{NAMESPACES_FILE}")
}

/// The bytes of the declaration: the prefixes sorted, one line, the same for every writer. The caller gives them already sorted and
/// without a duplicate (the check refuses anything else).
#[must_use]
pub fn namespaces_text(prefixes: &[CapabilityPrefix]) -> String {
    let words: Vec<String> = prefixes
        .iter()
        .map(|p| format!("\"{}\"", p.as_str()))
        .collect();
    format!(
        "# The capability prefixes this module declares. Read by the installer from the verified package only.\nprefixes = [{}]\n",
        words.join(", ")
    )
}
