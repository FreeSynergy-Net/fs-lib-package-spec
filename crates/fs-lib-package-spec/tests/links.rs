//! Pattern: none (test). The floors of a link and of the whole description: a link stays in the package, no two parts clash.

mod common;

use common::spec;
use fs_lib_package_spec::{Link, SpecFile, SpecRefusal};

#[test]
fn a_link_target_is_relative_and_never_climbs() {
    for bad in ["/etc/passwd", "../x", "a/../b", "", "a//b", "./a", "a\0b"] {
        assert_eq!(
            Link::new("/usr/bin/fs-x", bad).unwrap_err(),
            SpecRefusal::BadLinkTarget,
            "{bad:?}"
        );
    }
    assert!(Link::new("/usr/bin/fs-x", "fs-starter").is_ok());
    assert!(Link::new("/usr/bin/fs-x", "sub/y").is_ok());
    assert_eq!(
        Link::new("/tmp/x", "y").unwrap_err(),
        SpecRefusal::ForbiddenPlace
    );
}

#[test]
fn a_link_must_point_into_the_package_or_at_the_written_out_list() {
    let file = SpecFile::file(
        "/usr/share/freesynergy/programs/fs-demo/a",
        vec![1],
        0o644,
        false,
    )
    .unwrap();
    let dir = SpecFile::dir("/usr/share/freesynergy/programs/fs-demo", 0o755).unwrap();
    // beside the link, a file the package holds
    let own = Link::new("/usr/share/freesynergy/programs/fs-demo/b", "a").unwrap();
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
    let out = Link::new("/usr/bin/fs-evil", "sh").unwrap();
    assert_eq!(
        spec(vec![dir, file], vec![out]).check().unwrap_err(),
        SpecRefusal::LinkLeavesThePackage
    );
}

#[test]
fn two_parts_on_one_place_or_a_part_below_a_file_clash() {
    let a = SpecFile::file("/usr/share/freesynergy/x", vec![1], 0o644, false).unwrap();
    let again = SpecFile::file("/usr/share/freesynergy/x", vec![2], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![a.clone(), again], vec![]).check().unwrap_err(),
        SpecRefusal::Clash
    );
    let below = SpecFile::file("/usr/share/freesynergy/x/y", vec![1], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![a, below], vec![]).check().unwrap_err(),
        SpecRefusal::Clash
    );
    let link = Link::new("/usr/share/freesynergy/z", "x").unwrap();
    let under_link = SpecFile::file("/usr/share/freesynergy/z/q", vec![1], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![under_link], vec![link]).check().unwrap_err(),
        SpecRefusal::Clash
    );
}
