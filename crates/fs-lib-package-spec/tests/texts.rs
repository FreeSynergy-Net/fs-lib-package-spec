//! Pattern: none (test). The floors of the words and the free texts: nothing a writer would have to guard.

mod common;

use common::spec;
use fs_lib_package_spec::{Obsolete, PackageSpec, Req, ReqKind, SpecRefusal};

#[test]
fn a_word_with_a_space_a_line_break_a_quote_or_a_control_character_is_refused() {
    for bad in [
        "",
        "a b",
        "a\nb",
        "a\rb",
        "a\"b",
        "a$(x)",
        "-x",
        ".x",
        "a;b",
        "a/b",
        &"x".repeat(129),
    ] {
        for field in 0..9 {
            let mut s = spec(vec![], vec![]);
            match field {
                0 => s.name = bad.into(),
                1 => s.version = bad.into(),
                2 => s.release = bad.into(),
                3 => s.arch = bad.into(),
                4 => {
                    s.requires = vec![Req {
                        name: bad.into(),
                        at_least: None,
                        kind: ReqKind::Requires,
                    }];
                }
                5 => {
                    s.requires = vec![Req {
                        name: "ok".into(),
                        at_least: Some(bad.into()),
                        kind: ReqKind::Requires,
                    }];
                }
                6 => s.provides = vec![(bad.into(), "1".into())],
                7 => s.conflicts = vec![bad.into()],
                _ => {
                    s.obsoletes = vec![Obsolete {
                        name: "o".into(),
                        below: bad.into(),
                        kind: None,
                    }];
                }
            }
            assert_eq!(
                s.check().unwrap_err(),
                SpecRefusal::BadWord,
                "{bad:?} in field {field}"
            );
        }
    }
    let mut ok = spec(vec![], vec![]);
    ok.version = "1.2.3~rc.1".into();
    ok.requires = vec![Req {
        name: "fs-starter".into(),
        at_least: Some("0.0.14".into()),
        kind: ReqKind::Requires,
    }];
    assert!(ok.check().is_ok());
}

#[test]
fn the_free_texts_have_a_floor_each_so_no_writer_can_be_made_to_start_a_second_field() {
    let refused = |change: &dyn Fn(&mut PackageSpec)| {
        let mut s = spec(vec![], vec![]);
        change(&mut s);
        s.check().unwrap_err() == SpecRefusal::BadText
    };
    // the summary is ONE line: no line break, no carriage return, no tab, no escape, no NUL, not empty, bounded
    for bad in [
        "a\nX-Evil: yes",
        "a\rb",
        "a\tb",
        "a\u{1b}[31m",
        "a\0b",
        "",
        "   ",
        &"x".repeat(201),
    ] {
        assert!(refused(&|s| s.summary = bad.into()), "summary {bad:?}");
    }
    // the license is an expression of plain characters on one line
    for bad in ["MIT\nX", "MIT;rm", "MIT\"", "<MIT>", "", &"M".repeat(129)] {
        assert!(refused(&|s| s.license = bad.into()), "license {bad:?}");
    }
    // the address is http(s), one line, no white space, quote or angle bracket
    for bad in [
        "ftp://x",
        "https://a b",
        "https://a\nb",
        "https://a\"b",
        "https://a<b>",
        "javascript:x",
        "",
        &format!("https://{}", "a".repeat(2048)),
    ] {
        assert!(refused(&|s| s.url = Some(bad.into())), "url {bad:?}");
    }
    // the description may hold line breaks and tabs, nothing else of the control characters, and is bounded
    for bad in ["a\rb", "a\u{1b}b", "a\0b", &"x".repeat(16 * 1024 + 1)] {
        assert!(
            refused(&|s| s.description = bad.into()),
            "description {bad:?}"
        );
    }
    let mut ok = spec(vec![], vec![]);
    ok.summary = "A thing, with commas".into();
    ok.license = "MIT OR (Apache-2.0 AND BSD-3-Clause)".into();
    ok.url = Some("https://example.org/a?b=c&d=e".into());
    ok.description = "First line.\n\n\tSecond, indented.".into();
    assert!(ok.check().is_ok());
}

#[test]
fn the_invisible_format_characters_are_refused_in_the_single_line_texts_and_the_description() {
    let bad = [
        "a\u{202E}b",
        "a\u{2066}b",
        "a\u{200B}b",
        "a\u{2028}b",
        "a\u{2029}b",
        "a\u{FEFF}b",
        "a\u{200F}b",
    ];
    for text in bad {
        let mut s = spec(vec![], vec![]);
        s.summary = text.into();
        assert_eq!(
            s.check().unwrap_err(),
            SpecRefusal::BadText,
            "summary {text:?}"
        );
        let mut s = spec(vec![], vec![]);
        s.description = text.into();
        assert_eq!(
            s.check().unwrap_err(),
            SpecRefusal::BadText,
            "description {text:?}"
        );
    }
    // a plain non-ASCII letter is text, not hostile
    let mut s = spec(vec![], vec![]);
    s.summary = "Zeichnen für Vektoren".into();
    assert!(s.check().is_ok());
}
