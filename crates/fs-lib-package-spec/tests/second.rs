//! Pattern: none (test). The second commit: foreign `fs-` names, the whole `Cf` set, and the checked description.

mod common;

use common::spec;
use fs_lib_package_spec::{
    FOREIGN_FS_NAMES, Obsolete, PackageSpec, SpecFile, SpecRefusal, is_format_character,
};

#[test]
fn a_foreign_fs_package_cannot_be_named_even_though_it_starts_with_our_prefix() {
    assert_ne!(FOREIGN_FS_NAMES.as_slice(), []);
    for (name, reason) in FOREIGN_FS_NAMES {
        assert!(!reason.is_empty(), "{name} has no reason");
        for bad in [name.to_string(), format!("{name}-launcher")] {
            let refused = |change: &dyn Fn(&mut PackageSpec)| {
                let mut s = spec(vec![], vec![]);
                change(&mut s);
                s.check().unwrap_err() == SpecRefusal::NotOurName
            };
            assert!(refused(&|s| s.name = bad.clone()), "name {bad}");
            assert!(
                refused(&|s| s.obsoletes = vec![Obsolete {
                    name: bad.clone(),
                    below: "99".into(),
                    kind: None
                }]),
                "obsoletes {bad}"
            );
            assert!(
                refused(&|s| s.provides = vec![(bad.clone(), "1".into())]),
                "provides {bad}"
            );
            assert!(
                refused(&|s| s.conflicts = vec![bad.clone()]),
                "conflicts {bad}"
            );
        }
    }
    // a name that only shares letters with the foreign one is still ours
    let mut s = spec(vec![], vec![]);
    s.name = "fs-uaejs".into();
    assert!(s.check().is_ok());
}

#[test]
fn every_character_of_the_format_category_is_refused_and_plain_text_is_not() {
    for c in [
        '\u{00AD}',
        '\u{0600}',
        '\u{0605}',
        '\u{061C}',
        '\u{06DD}',
        '\u{070F}',
        '\u{0890}',
        '\u{08E2}',
        '\u{180E}',
        '\u{200B}',
        '\u{200D}',
        '\u{202A}',
        '\u{2060}',
        '\u{2066}',
        '\u{206F}',
        '\u{2028}',
        '\u{2029}',
        '\u{FEFF}',
        '\u{FFF9}',
        '\u{FFFB}',
        '\u{110BD}',
        '\u{13430}',
        '\u{1BCA0}',
        '\u{1D173}',
        '\u{E0001}',
        '\u{E0020}',
        '\u{E007F}',
    ] {
        assert!(is_format_character(c), "{c:?}");
        let mut s = spec(vec![], vec![]);
        s.summary = format!("a{c}b");
        assert_eq!(s.check().unwrap_err(), SpecRefusal::BadText, "{c:?}");
        assert_eq!(
            SpecFile::file(
                &format!("/usr/share/freesynergy/a{c}b"),
                vec![1],
                0o644,
                false
            )
            .unwrap_err(),
            SpecRefusal::BadPlace,
            "place {c:?}"
        );
    }
    for c in [
        'a',
        'ü',
        ' ',
        'あ',
        '\u{00AC}',
        '\u{00AE}',
        '\u{2027}',
        '\u{202F}',
        '\u{E0000}',
        '\u{E0080}',
    ] {
        assert!(!is_format_character(c), "{c:?}");
    }
}

#[test]
fn only_a_checked_description_becomes_a_checked_spec_and_it_reads_like_the_description() {
    let good = spec(vec![], vec![]);
    let checked = good.clone().checked().unwrap();
    assert_eq!(checked.name, "fs-demo");
    assert_eq!(checked.into_inner(), good);
    let mut bad = spec(vec![], vec![]);
    bad.name = "sudo".into();
    assert_eq!(bad.checked().unwrap_err(), SpecRefusal::NotOurName);
}
