# fs-lib-package-spec

The one description of a package (files, links, relations, replaced older packages) that the writers of the package file formats share (`fs-format-rpm`, `fs-format-deb`, `fs-format-msi`). A value only, with the floors a package must keep: no file format, no writer, no signing, no network, no file read, no clock.

**Future home (no library stays a home, user 24.12.2026):** the packages module (`fs-module-packages`), as a crate of its natives; until that module holds its natives inside its own repo and the writers read it from there, this repo is the interim home.

**State: first slice (local).** Moved out of the `fs-blueprint` crate of the release tool as part of the restructuring wave; the old name `RpmSpec` is retired.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
