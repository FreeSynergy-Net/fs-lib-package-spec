//! Pattern: Value Object (parse, don't validate) - A description that passed every check, and cannot change afterwards.

use std::ops::Deref;

use crate::refusal::SpecRefusal;
use crate::spec::PackageSpec;

/// A [`PackageSpec`] that [`PackageSpec::check`] accepted. Only [`PackageSpec::checked`] makes one, and it gives out no `&mut`, so a writer
/// that takes a `CheckedSpec` can never be handed an unchecked description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedSpec(PackageSpec);

impl CheckedSpec {
    /// The description back, to change it (it must then be checked again).
    #[must_use]
    pub fn into_inner(self) -> PackageSpec {
        self.0
    }
}

impl Deref for CheckedSpec {
    type Target = PackageSpec;

    fn deref(&self) -> &PackageSpec {
        &self.0
    }
}

impl PackageSpec {
    /// Check the description and keep the proof of it in the type.
    ///
    /// # Errors
    /// The refusals of [`PackageSpec::check`].
    pub fn checked(self) -> Result<CheckedSpec, SpecRefusal> {
        self.check()?;
        Ok(CheckedSpec(self))
    }
}
