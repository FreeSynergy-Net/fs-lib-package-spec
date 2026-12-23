# fs-lib-package-spec

The one description of a package (files, links, relations, replaced older packages) that the writers of the package file formats share (`fs-format-rpm`, `fs-format-deb`, `fs-format-msi`), and the one trait `PackageFormat` they are written behind. Data and a trait only: no file format, no signing, no network, no file read.

**State: first slice (local).** Moved out of the `fs-blueprint` crate of the release tool as part of the restructuring wave; the old name `RpmSpec` is retired.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
