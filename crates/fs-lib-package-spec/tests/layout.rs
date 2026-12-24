//! Pattern: none (test). Every kind has a row or a named refusal; a part outside the folders of its own kind's row is refused; the
//! kernel link rule; the extra executables.

mod common;

use common::spec;
use fs_lib_package_spec::{INSTALL_ROOTS, Link, PackageKind, PackageSpec, SpecFile, SpecRefusal};

const SERVICE: &str = "/usr/libexec/freesynergy/modules/fs-demo/service";

fn file(place: &str, mode: u16) -> SpecFile {
    SpecFile::file(place, vec![1], mode, false).unwrap()
}

fn with(kind: PackageKind, files: Vec<SpecFile>, links: Vec<Link>) -> PackageSpec {
    let mut made = spec(files, links);
    made.kind = kind;
    made
}

fn one(kind: PackageKind, place: &str) -> Result<(), SpecRefusal> {
    with(kind, vec![file(place, 0o644)], vec![]).check()
}

#[test]
fn library_and_tool_have_no_row_and_say_why() {
    for kind in [PackageKind::Library, PackageKind::Tool] {
        let refusal = kind.install_row().unwrap_err();
        assert_eq!(refusal.kind, kind);
        assert!(refusal.reason.contains("never an end-user package"));
        assert_eq!(
            one(kind, "/usr/share/freesynergy/programs/fs-demo/a"),
            Err(SpecRefusal::NoInstallRow)
        );
    }
}

#[test]
fn every_folder_of_every_row_lies_below_an_install_root() {
    for kind in PackageKind::ALL {
        let Ok(row) = kind.install_row() else {
            continue;
        };
        for folder in row.folders.iter().chain(row.link_folders) {
            let place = format!("{}/x", folder.path);
            assert!(
                INSTALL_ROOTS
                    .iter()
                    .any(|root| place.starts_with(root.path)),
                "{kind:?}: {}",
                folder.path
            );
        }
    }
}

#[test]
fn a_part_outside_the_folders_of_its_own_kind_is_refused_for_every_kind() {
    let launcher = "/usr/share/applications/net.freesynergy.x.desktop";
    let programs = "/usr/share/freesynergy/programs/fs-demo/a";
    let modules = "/usr/share/freesynergy/modules/fs-demo/a";
    let themes = "/usr/share/freesynergy/themes/fs-demo/a";
    let sound = "/usr/share/sounds/freesynergy-s/a";
    let formats = "/usr/share/freesynergy/formats/fs-demo/a";
    let own_data = |kind: &str| format!("/usr/share/freesynergy/{kind}/fs-demo/a");
    let everything = [
        SERVICE,
        launcher,
        programs,
        modules,
        themes,
        sound,
        formats,
        "/usr/bin/fs-x",
    ];
    let table: [(PackageKind, Vec<String>); 7] = [
        (PackageKind::Program, vec![programs.into(), launcher.into()]),
        (PackageKind::Module, vec![SERVICE.into(), modules.into()]),
        (PackageKind::Kernel, vec![SERVICE.into(), modules.into()]),
        (PackageKind::Operator, vec![own_data("operators")]),
        (PackageKind::Format, vec![formats.into()]),
        (PackageKind::Component, vec![own_data("components")]),
        (PackageKind::Theme, vec![themes.into(), sound.into()]),
    ];
    for (kind, own) in table {
        for place in &own {
            assert_eq!(one(kind, place), Ok(()), "{kind:?} {place}");
        }
        for place in everything.iter().filter(|p| !own.iter().any(|o| o == *p)) {
            assert_eq!(
                one(kind, place),
                Err(SpecRefusal::OutsideKindFolders),
                "{kind:?} {place}"
            );
        }
    }
}

#[test]
fn a_part_lies_in_the_folder_of_the_package_itself_never_directly_in_the_shared_one() {
    for place in [
        "/usr/share/freesynergy/programs/a",
        "/usr/share/freesynergy/programs/fs-other/a",
        "/usr/share/freesynergy/programs/fs-demo",
    ] {
        assert_eq!(
            one(PackageKind::Program, place),
            Err(SpecRefusal::OutsideKindFolders),
            "{place}"
        );
    }
    // the folder of the package itself is a folder entry, the shared folder is not a part of any package
    let own = SpecFile::dir("/usr/share/freesynergy/programs/fs-demo", 0o755).unwrap();
    assert_eq!(
        with(PackageKind::Program, vec![own], vec![]).check(),
        Ok(())
    );
    let shared = SpecFile::dir("/usr/share/freesynergy/programs", 0o755).unwrap();
    assert_eq!(
        with(PackageKind::Program, vec![shared], vec![]).check(),
        Err(SpecRefusal::OutsideKindFolders)
    );
    // below the service folder: one folder of its own, never a file directly in the shared one
    assert_eq!(
        one(
            PackageKind::Module,
            "/usr/libexec/freesynergy/modules/service"
        ),
        Err(SpecRefusal::OutsideKindFolders)
    );
}

fn kernel(link_name: &str, target: &str) -> Result<(), SpecRefusal> {
    let link = Link::into_service_folder(link_name, target).unwrap();
    with(PackageKind::Kernel, vec![file(SERVICE, 0o755)], vec![link]).check()
}

#[test]
fn a_kernel_package_may_put_one_link_named_like_itself_into_usr_bin_and_nothing_else_there() {
    assert_eq!(kernel("/usr/bin/fs-demo", SERVICE), Ok(()));
    // another name
    assert_eq!(
        kernel("/usr/bin/fs-other", SERVICE),
        Err(SpecRefusal::OutsideKindFolders)
    );
    // a regular file in /usr/bin
    assert_eq!(
        one(PackageKind::Kernel, "/usr/bin/fs-demo"),
        Err(SpecRefusal::OutsideKindFolders)
    );
    // a link that does not point at a file of the package itself
    let away = Link::into_service_folder(
        "/usr/bin/fs-demo",
        "/usr/libexec/freesynergy/modules/fs-other/service",
    )
    .unwrap();
    assert_eq!(
        with(PackageKind::Kernel, vec![file(SERVICE, 0o755)], vec![away]).check(),
        Err(SpecRefusal::LinkLeavesThePackage)
    );
    // a module and a theme have no link folder, and the absolute target must lie below the service folder
    let link = Link::into_service_folder("/usr/bin/fs-demo", SERVICE).unwrap();
    for kind in [PackageKind::Module, PackageKind::Theme] {
        assert_eq!(
            with(kind, vec![file(SERVICE, 0o755)], vec![link.clone()]).check(),
            Err(SpecRefusal::OutsideKindFolders),
            "{kind:?}"
        );
    }
    assert!(Link::into_service_folder("/usr/bin/fs-demo", "/usr/bin/sh").is_err());
}
