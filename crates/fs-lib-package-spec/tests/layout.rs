//! Pattern: none (test). Every kind has a row or a named refusal; a part outside the folders of its own kind's row is refused; the
//! command link rule.

mod common;

use common::spec;
use fs_lib_package_spec::{INSTALL_ROOTS, Link, PackageKind, PackageSpec, SpecFile, SpecRefusal};

fn file(place: &str, mode: u16) -> SpecFile {
    SpecFile::file(place, vec![1], mode, false).unwrap()
}

/// The package of a kind called `demo`: `fs-demo`, `fs-module-demo`, `fs-kernel-demo`, `fs-theme-demo` ...
fn named(kind: PackageKind, files: Vec<SpecFile>, links: Vec<Link>) -> PackageSpec {
    let mut made = spec(files, links);
    made.kind = kind;
    made.name = match kind {
        PackageKind::Program => "fs-demo".into(),
        other => format!("fs-{}-demo", other.word()),
    };
    made
}

fn one(kind: PackageKind, place: &str) -> Result<(), SpecRefusal> {
    named(kind, vec![file(place, 0o644)], vec![]).check()
}

const SERVICE: &str = "/usr/libexec/freesynergy/modules/demo/service";
const KERNEL_SERVICE: &str = "/usr/libexec/freesynergy/kernel/demo/service";

#[test]
fn library_and_tool_have_no_row_and_say_why() {
    for kind in [PackageKind::Library, PackageKind::Tool] {
        let refusal = kind.install_row().unwrap_err();
        assert_eq!(refusal.kind, kind);
        assert!(refusal.reason.contains("never an end-user package"));
        assert_eq!(
            one(kind, "/usr/share/freesynergy/programs/demo/a"),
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
    let programs = "/usr/share/freesynergy/programs/demo/a";
    let frontend = "/usr/share/freesynergy/frontends/demo/a";
    let modules = "/usr/share/freesynergy/modules/demo/a";
    let kernel_share = "/usr/share/freesynergy/kernel/demo/a";
    let themes = "/usr/share/freesynergy/themes/demo/a";
    let sound = "/usr/share/sounds/freesynergy-s/a";
    let formats = "/usr/share/freesynergy/formats/demo/a";
    let data = |kind: &str| format!("/usr/share/freesynergy/{kind}/demo/a");
    let everything = [
        SERVICE,
        KERNEL_SERVICE,
        kernel_share,
        launcher,
        programs,
        frontend,
        modules,
        themes,
        sound,
        formats,
        "/usr/bin/fs-x",
    ];
    let table: [(PackageKind, Vec<String>); 7] = [
        (
            PackageKind::Program,
            vec![programs.into(), frontend.into(), launcher.into()],
        ),
        (PackageKind::Module, vec![SERVICE.into(), modules.into()]),
        (
            PackageKind::Kernel,
            vec![KERNEL_SERVICE.into(), kernel_share.into()],
        ),
        (PackageKind::Operator, vec![data("operators")]),
        (PackageKind::Format, vec![formats.into()]),
        (PackageKind::Component, vec![data("components")]),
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
fn a_part_lies_in_the_folder_of_the_package_itself_never_in_another_ones_or_the_shared_one() {
    let refused = |kind, place| {
        assert_eq!(
            one(kind, place),
            Err(SpecRefusal::OutsideKindFolders),
            "{place}"
        );
    };
    refused(PackageKind::Program, "/usr/share/freesynergy/programs/a");
    refused(
        PackageKind::Program,
        "/usr/share/freesynergy/programs/other/a",
    );
    refused(PackageKind::Program, "/usr/share/freesynergy/programs/demo");
    // a module cannot place a file in another module's service folder or directly in the shared one
    refused(
        PackageKind::Module,
        "/usr/libexec/freesynergy/modules/other/service",
    );
    refused(
        PackageKind::Module,
        "/usr/libexec/freesynergy/modules/service",
    );
    refused(
        PackageKind::Kernel,
        "/usr/libexec/freesynergy/modules/other/service",
    );
    // the folder of the package itself is a folder entry; the shared folder is not a part of any package
    let own = SpecFile::dir("/usr/share/freesynergy/programs/demo", 0o755).unwrap();
    assert_eq!(
        named(PackageKind::Program, vec![own], vec![]).check(),
        Ok(())
    );
    let shared = SpecFile::dir("/usr/share/freesynergy/programs", 0o755).unwrap();
    assert_eq!(
        named(PackageKind::Program, vec![shared], vec![]).check(),
        Err(SpecRefusal::OutsideKindFolders)
    );
    // the self-description of a module lies directly in the shared folder, only its own
    assert_eq!(
        one(
            PackageKind::Module,
            "/usr/share/freesynergy/modules/demo.metainfo.xml"
        ),
        Ok(())
    );
    refused(
        PackageKind::Module,
        "/usr/share/freesynergy/modules/other.metainfo.xml",
    );
    refused(
        PackageKind::Program,
        "/usr/share/freesynergy/programs/demo.metainfo.xml",
    );
}

fn kernel(link_name: &str, target: &str) -> Result<(), SpecRefusal> {
    let link = Link::into_service_folder(link_name, target).unwrap();
    named(
        PackageKind::Kernel,
        vec![file(KERNEL_SERVICE, 0o755)],
        vec![link],
    )
    .check()
}

#[test]
fn a_command_link_is_named_like_the_package_and_a_kernel_link_points_into_its_own_service_folder() {
    assert_eq!(kernel("/usr/bin/fs-kernel-demo", KERNEL_SERVICE), Ok(()));
    assert_eq!(
        kernel("/usr/bin/fs-other", KERNEL_SERVICE),
        Err(SpecRefusal::OutsideKindFolders)
    );
    assert_eq!(
        one(PackageKind::Kernel, "/usr/bin/fs-kernel-demo"),
        Err(SpecRefusal::OutsideKindFolders)
    );
    let away = Link::into_service_folder(
        "/usr/bin/fs-kernel-demo",
        "/usr/libexec/freesynergy/kernel/other/service",
    )
    .unwrap();
    assert_eq!(
        named(
            PackageKind::Kernel,
            vec![file(KERNEL_SERVICE, 0o755)],
            vec![away]
        )
        .check(),
        Err(SpecRefusal::LinkLeavesThePackage)
    );
    // a program: exactly /usr/bin/<package>, never another command (not the starter)
    let own = Link::new("/usr/bin/fs-demo", "fs-starter").unwrap();
    assert_eq!(
        named(PackageKind::Program, vec![], vec![own]).check(),
        Ok(())
    );
    let shadow = Link::new("/usr/bin/fs-other", "fs-starter").unwrap();
    assert_eq!(
        named(
            PackageKind::Program,
            vec![file("/usr/share/freesynergy/programs/demo/fs-demo", 0o644)],
            vec![shadow]
        )
        .check(),
        Err(SpecRefusal::OutsideKindFolders)
    );
    // a module and a theme have no link folder at all
    let link = Link::into_service_folder("/usr/bin/fs-module-demo", KERNEL_SERVICE).unwrap();
    for kind in [PackageKind::Module, PackageKind::Theme] {
        // neither the link folder nor the kernel service folder reaches a module or a theme
        assert!(
            named(kind, vec![file(SERVICE, 0o755)], vec![link.clone()])
                .check()
                .is_err(),
            "{kind:?}"
        );
    }
    assert!(Link::into_service_folder("/usr/bin/fs-demo", "/usr/bin/sh").is_err());
}

#[test]
fn the_real_file_lists_of_a_module_a_program_and_a_frontend_pass() {
    let module = named(
        PackageKind::Module,
        [
            ("/usr/libexec/freesynergy/modules/demo/service", 0o755),
            (
                "/usr/libexec/freesynergy/modules/demo/catalog/commands.json",
                0o644,
            ),
            (
                "/usr/libexec/freesynergy/modules/demo/catalog/texts/en.c7092522.mf2b",
                0o644,
            ),
            (
                "/usr/libexec/freesynergy/modules/demo/catalog/types.bin",
                0o644,
            ),
            ("/usr/share/freesynergy/modules/demo.metainfo.xml", 0o644),
            ("/usr/share/licenses/fs-module-demo/LICENSE-MIT", 0o644),
        ]
        .iter()
        .map(|(p, m)| file(p, *m))
        .collect(),
        vec![],
    );
    assert_eq!(module.check(), Ok(()));
    let program = named(
        PackageKind::Program,
        [
            "/usr/share/applications/net.freesynergy.Demo.desktop",
            "/usr/share/freesynergy/programs/demo/catalog/settings.toml",
            "/usr/share/freesynergy/programs/demo/forms/demo.toml",
            "/usr/share/freesynergy/programs/demo/scaffold.toml",
            "/usr/share/licenses/fs-demo/LICENSE-MIT",
            "/usr/share/freesynergy/frontends/demo/demo-tiles.metainfo.xml",
        ]
        .iter()
        .map(|p| file(p, 0o644))
        .collect(),
        vec![Link::new("/usr/bin/fs-demo", "fs-starter").unwrap()],
    );
    assert_eq!(program.check(), Ok(()));
}
