//! Pattern: none (test). Every kind has a row or a named refusal; the folders of the rows lie below the install roots.

#[test]
fn library_and_tool_have_no_row_and_say_why() {
    for kind in [PackageKind::Library, PackageKind::Tool] {
        let refusal = kind.install_row().unwrap_err();
        assert_eq!(refusal.kind, kind);
        assert!(refusal.reason.contains("never an end-user package"));
    }
}

#[test]
fn every_other_kind_has_a_row_below_an_install_root() {
    for kind in PackageKind::ALL {
        let Ok(row) = kind.install_row() else {
            continue;
        };
        for folder in [row.share, row.libexec].into_iter().flatten() {
            let place = format!("{folder}/x");
            assert!(
                INSTALL_ROOTS
                    .iter()
                    .any(|root| place.starts_with(root.path)),
                "{kind:?}: {folder}"
            );
        }
    }
}

#[test]
fn module_and_kernel_share_one_row_and_only_a_program_gets_a_command_link() {
    assert_eq!(
        PackageKind::Module.install_row(),
        PackageKind::Kernel.install_row()
    );
    for kind in PackageKind::ALL {
        if let Ok(row) = kind.install_row() {
            assert_eq!(row.command_and_launcher, kind == PackageKind::Program);
        }
    }
}

use common::spec;
use fs_lib_package_spec::{INSTALL_ROOTS, Link, PackageKind, PackageSpec, SpecFile, SpecRefusal};

mod common;

fn with(kind: PackageKind, place: &str) -> PackageSpec {
    let mut made = spec(
        vec![SpecFile::file(place, vec![1], 0o644, false).unwrap()],
        vec![],
    );
    made.kind = kind;
    made
}

#[test]
fn a_part_outside_the_folders_of_its_own_kind_is_refused_for_every_kind() {
    let service = "/usr/libexec/freesynergy/modules/m/service";
    let shared_libexec = "/usr/libexec/freesynergy/modules/service";
    let command = "/usr/bin/fs-x";
    let launcher = "/usr/share/applications/net.freesynergy.x.desktop";
    let programs = "/usr/share/freesynergy/programs/p/a";
    let modules = "/usr/share/freesynergy/modules/m/a";
    let themes = "/usr/share/freesynergy/themes/t/a";
    let sound = "/usr/share/sounds/freesynergy-s/a";
    // (kind, places that are its own, places that must be refused)
    let table: [(PackageKind, &[&str], &[&str]); 7] = [
        (
            PackageKind::Program,
            &[programs, command, launcher],
            &[service, modules, themes, sound],
        ),
        (
            PackageKind::Module,
            &[service, modules],
            &[command, launcher, programs, themes, shared_libexec],
        ),
        (
            PackageKind::Kernel,
            &[service, modules],
            &[command, launcher, programs, themes, shared_libexec],
        ),
        (
            PackageKind::Operator,
            &["/usr/share/freesynergy/operators/o/a"],
            &[service, command, launcher, programs, modules, themes],
        ),
        (
            PackageKind::Format,
            &["/usr/share/freesynergy/formats/f/a"],
            &[service, command, launcher, programs, modules, themes],
        ),
        (
            PackageKind::Component,
            &["/usr/share/freesynergy/components/c/a"],
            &[service, command, launcher, programs, modules, themes],
        ),
        (
            PackageKind::Theme,
            &[themes, sound],
            &[service, command, launcher, programs, modules],
        ),
    ];
    for (kind, own, refused) in table {
        for place in own {
            assert_eq!(with(kind, place).check(), Ok(()), "{kind:?} {place}");
        }
        for place in refused {
            assert_eq!(
                with(kind, place).check(),
                Err(SpecRefusal::OutsideKindFolders),
                "{kind:?} {place}"
            );
        }
    }
    // a link too: a theme can not put a command link
    let mut theme = spec(
        vec![],
        vec![Link::new("/usr/bin/fs-evil", "fs-starter").unwrap()],
    );
    theme.kind = PackageKind::Theme;
    assert_eq!(theme.check(), Err(SpecRefusal::OutsideKindFolders));
    // the shared folder itself is no part of a package
    assert_eq!(
        with(PackageKind::Module, "/usr/libexec/freesynergy/modules").check(),
        Err(SpecRefusal::OutsideKindFolders)
    );
}

#[test]
fn a_library_or_a_tool_package_is_refused_as_a_whole() {
    for kind in [PackageKind::Library, PackageKind::Tool] {
        assert_eq!(
            with(kind, "/usr/share/freesynergy/programs/p/a").check(),
            Err(SpecRefusal::NoInstallRow)
        );
    }
}
