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

const MODULE_SERVICE: &str = "/usr/libexec/freesynergy/modules/fs-demo/service";
const TAKE: &str = "/usr/libexec/freesynergy/modules/fs-demo/fs-demo-take";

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
    assert_eq!(plain.check(), Err(SpecRefusal::ExtraBinary(Extra::NoStem)));
}

#[test]
fn only_a_service_row_takes_extra_binaries() {
    for kind in PackageKind::ALL {
        let Ok(row) = kind.install_row() else {
            continue;
        };
        let service = matches!(kind, PackageKind::Module | PackageKind::Kernel);
        let names = vec!["fs-demo-take".to_string()];
        assert_eq!(
            row.extra_binaries("fs-module-demo", &names).is_ok(),
            service,
            "{kind:?}"
        );
    }
}
