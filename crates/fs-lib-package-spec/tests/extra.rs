//! Pattern: none (test). The extra executables of a module or kernel package: the stem rule, the ceiling, the match with the files.

mod common;

use common::spec;
use fs_lib_package_spec::{
    ExtraBinaryRefusal as Extra, MAX_EXTRA_BINARIES, PackageKind, PackageSpec, SpecFile,
    SpecRefusal,
};

fn file(place: &str, mode: u16) -> SpecFile {
    SpecFile::file(place, vec![1], mode, false).unwrap()
}

fn with(kind: PackageKind, files: Vec<SpecFile>) -> PackageSpec {
    let mut made = spec(files, vec![]);
    made.kind = kind;
    made
}

fn module_with(extra: &[&str], files: &[(&str, u16)]) -> PackageSpec {
    let mut made = with(
        PackageKind::Module,
        files.iter().map(|(p, m)| file(p, *m)).collect(),
    );
    made.name = "fs-module-demo".into();
    made.extra_binaries = extra.iter().map(|n| (*n).to_string()).collect();
    made
}

const MODULE_SERVICE: &str = "/usr/libexec/freesynergy/modules/demo/service";
const TAKE: &str = "/usr/libexec/freesynergy/modules/demo/fs-demo-take";

#[test]
fn extra_binaries_start_with_the_stem_of_the_package_and_match_the_files_both_ways() {
    let ok = module_with(&["fs-demo-take"], &[(MODULE_SERVICE, 0o755), (TAKE, 0o755)]);
    assert_eq!(ok.check(), Ok(()));
    let refused = |extra: &[&str], files: &[(&str, u16)], why: Extra| {
        assert_eq!(
            module_with(extra, files).check(),
            Err(SpecRefusal::ExtraBinary(why)),
            "{extra:?}"
        );
    };
    let both = &[(MODULE_SERVICE, 0o755), (TAKE, 0o755)];
    refused(&["fs-installer"], both, Extra::WrongStem);
    refused(&["fs-demo"], both, Extra::WrongStem);
    refused(&["fs-demo-"], both, Extra::BadName);
    for bad in [
        "fs-demo-Take",
        "fs-demo-a.b",
        "fs-demo-a b",
        "fs-demo-\u{202e}x",
    ] {
        refused(&[bad], both, Extra::BadName);
    }
    refused(&["fs-demo-take", "fs-demo-take"], both, Extra::Twice);
    let many: Vec<String> = (0..=MAX_EXTRA_BINARIES)
        .map(|i| format!("fs-demo-x{i}"))
        .collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    refused(&many, both, Extra::TooMany);
    // listed but not in the build, in the build but not listed, not executable
    refused(
        &["fs-demo-take"],
        &[(MODULE_SERVICE, 0o755)],
        Extra::ListAndFilesDiffer,
    );
    refused(&[], both, Extra::ListAndFilesDiffer);
    refused(
        &["fs-demo-take"],
        &[(MODULE_SERVICE, 0o755), (TAKE, 0o644)],
        Extra::ListAndFilesDiffer,
    );
    // a package that is not fs-module-/fs-kernel- has no stem
    let mut plain = module_with(&["fs-demo-take"], both);
    plain.name = "fs-demo".into();
    // the name rule of the kind comes first
    assert_eq!(plain.check(), Err(SpecRefusal::OutsideKindFolders));
}

#[test]
fn only_a_service_row_takes_extra_binaries() {
    for kind in PackageKind::ALL {
        let Ok(row) = kind.install_row() else {
            continue;
        };
        let service = matches!(kind, PackageKind::Module | PackageKind::Kernel);
        let package = format!("{}demo", row.prefix);
        let stem = if kind == PackageKind::Kernel {
            package.clone()
        } else {
            "fs-demo".to_string()
        };
        let names = vec![format!("{stem}-take")];
        assert_eq!(
            row.extra_binaries(&package, &names).is_ok(),
            service,
            "{kind:?}"
        );
    }
}

#[test]
fn data_files_beside_the_service_are_free_but_every_executable_must_be_the_service_or_listed() {
    let data = "/usr/libexec/freesynergy/modules/demo/catalog/commands.json";
    let service = (MODULE_SERVICE, 0o755);
    assert_eq!(module_with(&[], &[service, (data, 0o644)]).check(), Ok(()));
    // an executable that is not listed, or hidden in a subfolder, or in another module's folder
    let hidden = "/usr/libexec/freesynergy/modules/demo/catalog/tool";
    let refused = module_with(&[], &[service, (hidden, 0o755)]).check();
    assert_eq!(
        refused,
        Err(SpecRefusal::ExtraBinary(Extra::ListAndFilesDiffer))
    );
    let other = "/usr/libexec/freesynergy/modules/other/service";
    assert_eq!(
        module_with(&[], &[service, (other, 0o755)]).check(),
        Err(SpecRefusal::OutsideKindFolders)
    );
    // listed without a service next to it
    assert_eq!(
        module_with(&["fs-demo-take"], &[(TAKE, 0o755)]).check(),
        Err(SpecRefusal::ExtraBinary(Extra::ListAndFilesDiffer))
    );
}

#[test]
fn a_kernel_package_has_its_own_stem_and_its_own_service_folder() {
    let service = "/usr/libexec/freesynergy/kernel/demo/service";
    let take = "/usr/libexec/freesynergy/kernel/demo/fs-kernel-demo-take";
    let mut kernel = with(
        PackageKind::Kernel,
        vec![file(service, 0o755), file(take, 0o755)],
    );
    kernel.name = "fs-kernel-demo".into();
    kernel.extra_binaries = vec!["fs-kernel-demo-take".into()];
    assert_eq!(kernel.check(), Ok(()));
    // the module stem is no kernel stem
    kernel.extra_binaries = vec!["fs-demo-take".into()];
    assert_eq!(
        kernel.check(),
        Err(SpecRefusal::ExtraBinary(Extra::WrongStem))
    );
}
