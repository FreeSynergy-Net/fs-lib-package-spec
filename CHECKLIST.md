# fs-lib-package-spec checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch is reviewed and landed
- [ ] 24.12. M1: the floors of this crate decide what installs as ROOT, so it needs its own `[[approval.repo]] fs-lib-package-spec` line and a security entry by name; it is NOT a pure unlisted value
- [ ] 24.12. The kind of `package-description` as DATA (a sheet next to this crate), with `conflicts` as (name, below): align the value with it
- [ ] 24.12. Land heads: the writers depend on this crate by PATH today; a land head uses the registry version only, after this crate is indexed
- [ ] 24.12. The other crates that refuse invisible characters (`fs-format-targz`, `fs-lib-git`) call `is_format_character` instead of their own list, once this crate is released and indexed
- [ ] 24.12. Capability prefixes are BUILT here (CapabilityPrefix, `kind`, `capability_prefixes`, the `namespaces.toml` file checked byte for byte against the list). Left: (1) the writers (`fs-format-rpm`, `-deb`, `-msi`) set `kind` and `capability_prefixes` in their spec literals when they move to this version (no code change in a writer: the file is a normal file of the spec); (2) the installer (C3) reads the file from a VERIFIED package, checks the reserved kernel prefixes from `fs-kernel-interfaces` and the claims of other publishers, keeps tombstones and the state file (pair 1 corrections 2 to 4); (3) the starter (C10) reads the verified result; (4) the release tool writes the file for every module package from the module's own declaration (owner C12/C7).
