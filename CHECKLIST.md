# fs-lib-package-spec checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch is reviewed and landed
- [x] 24.12. `Obsolete::kind` is the closed `PackageKind` (done)
- [ ] 24.12. M1: the floors of this crate decide what installs as ROOT, so it needs its own `[[approval.repo]] fs-lib-package-spec` line and a security entry by name; it is NOT a pure unlisted value
- [ ] 24.12. The kind of `package-description` as DATA (a sheet next to this crate), with `conflicts` as (name, below): align the value with it
- [ ] 24.12. Land heads: the writers depend on this crate by PATH today; a land head uses the registry version only, after this crate is indexed
- [ ] 24.12. A `CheckedSpec` that only `check()` mints and every writer takes, so a writer cannot be handed an unchecked description (today each writer calls `check()` first, with a row)
