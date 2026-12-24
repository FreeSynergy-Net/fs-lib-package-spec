//! Pattern: none (test). Every kind has a row or a named refusal; the folders of the rows lie below the install roots.

use fs_lib_package_spec::{INSTALL_ROOTS, PackageKind};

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
