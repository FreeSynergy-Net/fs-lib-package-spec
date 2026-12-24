//! The capability prefixes a module declares: the shape, the module-only rule, and the declaration file that must match.

mod common;

use common::spec;
use fs_lib_package_spec::{
    CapabilityPrefix, MAX_PREFIXES, PREFIX_MAX_LEN, PackageKind, PackageSpec, SpecFile,
    SpecRefusal, namespaces_place, namespaces_text,
};

fn prefix(word: &str) -> CapabilityPrefix {
    CapabilityPrefix::new(word).expect("a good prefix")
}

fn module(words: &[&str]) -> PackageSpec {
    let prefixes: Vec<CapabilityPrefix> = words.iter().map(|w| prefix(w)).collect();
    let file = SpecFile::file(
        &namespaces_place("fs-module-demo"),
        namespaces_text(&prefixes).into_bytes(),
        0o644,
        false,
    )
    .expect("the place is allowed");
    let mut made = spec(vec![file], Vec::new());
    made.kind = PackageKind::Module;
    made.name = "fs-module-demo".into();
    made.capability_prefixes = prefixes;
    made
}

#[test]
fn a_module_with_its_declaration_is_accepted() {
    assert!(module(&["schedule", "source"]).checked().is_ok());
    assert!(spec(Vec::new(), Vec::new()).checked().is_ok());
}

#[test]
fn a_bad_word_is_refused() {
    let long = "a".repeat(PREFIX_MAX_LEN + 1);
    for bad in [
        "",
        "Source",
        "1source",
        "-source",
        "source-",
        "so--urce",
        "so.urce",
        "sou rce",
        "sourcé",
        "so\u{200B}urce",
        &long,
    ] {
        assert_eq!(
            CapabilityPrefix::new(bad),
            Err(SpecRefusal::BadPrefix),
            "{bad:?}"
        );
    }
    assert!(CapabilityPrefix::new(&"a".repeat(PREFIX_MAX_LEN)).is_ok());
    assert!(CapabilityPrefix::new("my-prefix2").is_ok());
}

#[test]
fn more_than_eight_unsorted_or_duplicate_prefixes_are_refused() {
    let nine = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    assert_eq!(nine.len(), MAX_PREFIXES + 1);
    assert_eq!(module(&nine).checked().err(), Some(SpecRefusal::BadPrefix));
    assert_eq!(module(&nine[..8]).checked().map(drop), Ok(()));
    assert_eq!(
        module(&["b", "a"]).checked().err(),
        Some(SpecRefusal::BadPrefix)
    );
    assert_eq!(
        module(&["a", "a"]).checked().err(),
        Some(SpecRefusal::BadPrefix)
    );
}

#[test]
fn only_a_module_may_declare() {
    for kind in PackageKind::ALL
        .into_iter()
        .filter(|k| *k != PackageKind::Module)
    {
        let mut other = module(&["source"]);
        other.kind = kind;
        assert_eq!(
            other.checked().err(),
            Some(SpecRefusal::BadPrefix),
            "{kind:?}"
        );
    }
}

#[test]
fn the_file_and_the_list_can_never_differ() {
    let mut missing = module(&["source"]);
    missing.files.clear();
    assert_eq!(missing.checked().err(), Some(SpecRefusal::BadPrefix));
    let mut other_bytes = module(&["source"]);
    other_bytes.capability_prefixes = vec![prefix("other")];
    assert_eq!(other_bytes.checked().err(), Some(SpecRefusal::BadPrefix));
    let mut no_list = module(&["source"]);
    no_list.capability_prefixes.clear();
    assert_eq!(no_list.checked().err(), Some(SpecRefusal::BadPrefix));
}

#[test]
fn the_declaration_text_is_the_same_for_every_writer() {
    assert_eq!(
        namespaces_text(&[prefix("schedule"), prefix("source")]),
        "# The capability prefixes this module declares. Read by the installer from the verified package only.\nprefixes = [\"schedule\", \"source\"]\n"
    );
}
