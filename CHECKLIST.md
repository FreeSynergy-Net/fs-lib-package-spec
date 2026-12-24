# fs-lib-package-spec checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch is reviewed and landed
- [x] 24.12. `Obsolete::kind` is the closed `PackageKind` (done)
- [ ] 24.12. M1: the floors of this crate decide what installs as ROOT, so it needs its own `[[approval.repo]] fs-lib-package-spec` line and a security entry by name; it is NOT a pure unlisted value
- [ ] 24.12. The kind of `package-description` as DATA (a sheet next to this crate), with `conflicts` as (name, below): align the value with it
- [ ] 24.12. Land heads: the writers depend on this crate by PATH today; a land head uses the registry version only, after this crate is indexed
- [x] 24.12. `CheckedSpec`: only `PackageSpec::checked()` mints one and every writer (`fs-format-rpm`, `-deb`, `-msi`) takes it (done; the writers move to the registry version of this crate once it is tagged and indexed)
- [x] 24.12. TAG condition: foreign `fs-` names are refused through `FOREIGN_FS_NAMES` (done, second commit); the list grows with a security row whenever a foreign `fs-` package is found in a distribution
- [ ] 24.12. The other crates that refuse invisible characters (`fs-format-targz`, `fs-lib-git`) call `is_format_character` instead of their own list, once this crate is released and indexed
- [ ] 24.12. CAPABILITY PREFIXES (ruling of pair 1, joint-capabilities-from-catalog-2026-12-24; no building before fs-kernel-os 0.10.0 lands). A module package DECLARES the namespaces of its capabilities. Proposed field, to be confirmed by pair 1 (a paper only if they cut it differently):
  1. Name and shape: `PackageSpec::capability_prefixes: Vec<CapabilityPrefix>`; `CapabilityPrefix` is a checked value (one constructor): one lowercase word `[a-z][a-z0-9-]*`, 1 to 24 characters, no dot (the prefix of `source.add` is `source`); no invisible or format characters (`is_format_character`).
  2. Limits: at most 8 prefixes per package, no duplicates, stored sorted; `checked()` refuses more, a duplicate or a bad word (CannotProve-style refusal, as the other floors). Only a package of kind module may declare any; every other kind must have an empty list.
  3. Reserved (pair 1 correction 1): the reserved kernel prefixes live ONLY in fs-kernel-interfaces (C6). This crate checks the syntax only, or imports that list; NEVER a second literal.
  4. Where it travels: as ONE plain data file in the package payload (`<share>/<name>/namespaces.toml`, text only, written by every writer from the spec; the format-specific header has no copy), so the package signature covers it and the three writers (rpm, deb, msi) carry it the same way.
  5. Where the signer binds it: NOT in this crate. "Signer" = the publisher identity in the trust store (a proven key rotation of the same publisher keeps the claim). The installer (C3) reads the file only from a VERIFIED package and records (prefix, package name, signer fingerprint); a second package claiming a held prefix is refused, and a reinstall by another signer cannot take it over. This crate only checks the shape.
  6. Rows: a bad word, a dot, an over-long word, nine prefixes, a duplicate, a non-module kind with a prefix, and a byte-identical write of the data file by the three writers.
  Tell: C3 (installer records and checks; module packages declare), C10 (starter reads the verified result only; how it gets it is open with C12), C6 (reserved list).
  7. Installer side (pair 1 corrections 2 and 4, for C3; not this crate): claims survive uninstall as tombstones; a different publisher needs a human decision, and AI releases naming those words are dropped on that change; claims and tombstones are counted by the owner-only state file outside the database (high-water mark). Full text: .scratch/advisor1/joint-capability-prefix-field-2026-12-24.txt.
