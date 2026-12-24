//! The shared description the floors are tried on.

use fs_lib_package_spec::{Link, PackageKind, PackageSpec, SpecFile};

pub fn spec(files: Vec<SpecFile>, links: Vec<Link>) -> PackageSpec {
    PackageSpec {
        name: "fs-demo".into(),
        arch: "noarch".into(),
        version: "1.0.0".into(),
        release: "1".into(),
        license: "MIT".into(),
        summary: "s".into(),
        description: "d".into(),
        url: None,
        files,
        links,
        requires: Vec::new(),
        provides: Vec::new(),
        obsoletes: Vec::new(),
        conflicts: Vec::new(),
        source_date: 0,
        kind: PackageKind::Program,
        capability_prefixes: Vec::new(),
        extra_binaries: Vec::new(),
    }
}
