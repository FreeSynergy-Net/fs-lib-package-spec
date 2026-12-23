//! Pattern: none (test). The floors of the description: what a package must never do cannot be built.

use fs_lib_package_spec::{Link, PackageSpec, SpecFile, SpecRefusal};

fn spec(files: Vec<SpecFile>, links: Vec<Link>) -> PackageSpec {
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
    }
}

#[test]
fn setuid_setgid_sticky_and_writable_modes_are_refused() {
    for mode in [0o4755, 0o2755, 0o1755, 0o775, 0o757, 0o666, 0o10_000] {
        assert_eq!(
            SpecFile::file("/usr/bin/x", Vec::new(), mode, false).unwrap_err(),
            SpecRefusal::BadMode,
            "{mode:o}"
        );
    }
    assert!(SpecFile::file("/usr/bin/x", Vec::new(), 0o755, false).is_ok());
    assert!(SpecFile::dir("/usr/share/x", 0o755).is_ok());
    assert_eq!(
        SpecFile::dir("/usr/share/x", 0o777).unwrap_err(),
        SpecRefusal::BadMode
    );
}

#[test]
fn a_place_must_be_an_absolute_path_of_plain_parts() {
    for bad in [
        "usr/bin/x",
        "/",
        "/usr//x",
        "/usr/./x",
        "/usr/../etc/x",
        "/usr/x\0y",
        "",
    ] {
        assert_eq!(
            SpecFile::file(bad, Vec::new(), 0o644, false).unwrap_err(),
            SpecRefusal::BadPlace,
            "{bad:?}"
        );
    }
}

#[test]
fn temporary_device_run_and_kernel_places_are_refused() {
    for bad in [
        "/tmp/x",
        "/var/tmp/x",
        "/dev/x",
        "/run/x",
        "/var/run/x",
        "/proc/x",
        "/sys/x",
        "/dev",
    ] {
        assert_eq!(
            SpecFile::file(bad, Vec::new(), 0o644, false).unwrap_err(),
            SpecRefusal::ForbiddenPlace,
            "{bad}"
        );
    }
    // a place that only STARTS with the same letters is fine
    assert!(SpecFile::file("/usr/share/tmpl/x", Vec::new(), 0o644, false).is_ok());
    assert!(SpecFile::file("/usr/share/devices/x", Vec::new(), 0o644, false).is_ok());
    assert!(SpecFile::file("/devices/x", Vec::new(), 0o644, false).is_ok());
}

#[test]
fn a_link_target_is_relative_and_never_climbs() {
    for bad in ["/etc/passwd", "../x", "a/../b", "", "a//b", "./a", "a\0b"] {
        assert_eq!(
            Link::new("/usr/bin/x", bad).unwrap_err(),
            SpecRefusal::BadLinkTarget,
            "{bad:?}"
        );
    }
    assert!(Link::new("/usr/bin/x", "fs-starter").is_ok());
    assert!(Link::new("/usr/bin/x", "sub/y").is_ok());
    assert_eq!(
        Link::new("/tmp/x", "y").unwrap_err(),
        SpecRefusal::ForbiddenPlace
    );
}

#[test]
fn a_link_must_point_into_the_package_or_at_the_written_out_list() {
    let file = SpecFile::file("/usr/share/fs-demo/a", vec![1], 0o644, false).unwrap();
    let dir = SpecFile::dir("/usr/share/fs-demo", 0o755).unwrap();
    // beside the link, a file the package holds
    let own = Link::new("/usr/share/fs-demo/b", "a").unwrap();
    assert!(
        spec(vec![dir.clone(), file.clone()], vec![own])
            .check()
            .is_ok()
    );
    // the command link at the starter is on the list
    let command = Link::new("/usr/bin/fs-demo", "fs-starter").unwrap();
    assert!(
        spec(vec![dir.clone(), file.clone()], vec![command])
            .check()
            .is_ok()
    );
    // a link at something the package does not hold
    let out = Link::new("/usr/bin/evil", "sh").unwrap();
    assert_eq!(
        spec(vec![dir, file], vec![out]).check().unwrap_err(),
        SpecRefusal::LinkLeavesThePackage
    );
}

#[test]
fn two_parts_on_one_place_or_a_part_below_a_file_clash() {
    let a = SpecFile::file("/usr/share/x", vec![1], 0o644, false).unwrap();
    let again = SpecFile::file("/usr/share/x", vec![2], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![a.clone(), again], vec![]).check().unwrap_err(),
        SpecRefusal::Clash
    );
    let below = SpecFile::file("/usr/share/x/y", vec![1], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![a, below], vec![]).check().unwrap_err(),
        SpecRefusal::Clash
    );
    let link = Link::new("/usr/share/z", "x").unwrap();
    let under_link = SpecFile::file("/usr/share/z/q", vec![1], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![under_link], vec![link]).check().unwrap_err(),
        SpecRefusal::Clash
    );
}
