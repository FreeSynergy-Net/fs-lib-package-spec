//! Pattern: none (test). The kinds of a replaced package and the names a package may own.

mod common;

use common::spec;
use fs_lib_package_spec::{Obsolete, PackageKind, PackageSpec, Req, ReqKind, SpecRefusal};

#[test]
fn the_kind_of_a_replaced_package_is_a_closed_set() {
    for kind in [
        PackageKind::App,
        PackageKind::Module,
        PackageKind::Data,
        PackageKind::Frontend,
        PackageKind::Set,
    ] {
        assert_eq!(PackageKind::parse(kind.word()), Some(kind));
    }
    assert_eq!(PackageKind::parse("nonsense"), None);
}

#[test]
fn a_package_of_ours_cannot_name_a_package_of_the_system_to_replace_remove_or_shadow() {
    let refused = |change: &dyn Fn(&mut PackageSpec)| {
        let mut s = spec(vec![], vec![]);
        change(&mut s);
        s.check().unwrap_err() == SpecRefusal::NotOurName
    };
    // obsoleting makes the package manager REMOVE the named package as root
    assert!(refused(&|s| s.obsoletes = vec![Obsolete {
        name: "openssh-server".into(),
        below: "99".into(),
        kind: None
    }]));
    // providing a name is a false dependency, conflicting makes an install fail or remove it
    assert!(refused(&|s| s.provides = vec![("sudo".into(), "1".into())]));
    assert!(refused(&|s| s.conflicts = vec!["bash".into()]));
    // the package itself must be ours, and a name that only looks like ours is not
    assert!(refused(&|s| s.name = "sudo".into()));
    assert!(refused(&|s| s.obsoletes = vec![Obsolete {
        name: "fs".into(),
        below: "1".into(),
        kind: None
    }]));
    assert!(refused(&|s| s.obsoletes = vec![Obsolete {
        name: "fsx-old".into(),
        below: "1".into(),
        kind: None
    }]));
    // requires may still name system packages
    let mut s = spec(vec![], vec![]);
    s.requires = vec![Req {
        name: "openssl-libs".into(),
        at_least: Some("3.0".into()),
        kind: ReqKind::Requires,
    }];
    assert!(s.check().is_ok());
    // ours, and the one written-out legacy name
    let mut s = spec(vec![], vec![]);
    s.provides = vec![
        ("fs-form".into(), "2".into()),
        ("freesynergy-form-source".into(), "2".into()),
    ];
    s.obsoletes = vec![Obsolete {
        name: "fs-old".into(),
        below: "1.0".into(),
        kind: None,
    }];
    s.conflicts = vec!["fs-other".into()];
    assert!(s.check().is_ok());
}
