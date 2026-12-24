//! Pattern: none (test). The floors of the description: what a package must never do cannot be built.

use fs_lib_package_spec::{
    Link, Obsolete, PackageKind, PackageSpec, Req, ReqKind, SpecFile, SpecRefusal,
};

fn spec(files: Vec<SpecFile>, links: Vec<Link>) -> PackageSpec {
    PackageSpec {
        name: "fs-demo".into(),
        arch: "noarch".into(),
        version: "1.0.0".into(),
        release: "1".into(),
        license: "MIT".into(),
        summary: "s".into(),
        description: "d".into(),
        url: None,
        files,
        links,
        requires: Vec::new(),
        provides: Vec::new(),
        obsoletes: Vec::new(),
        conflicts: Vec::new(),
        source_date: 0,
    }
}

#[test]
fn setuid_setgid_sticky_and_writable_modes_are_refused() {
    for mode in [0o4755, 0o2755, 0o1755, 0o775, 0o757, 0o666, 0o10_000] {
        assert_eq!(
            SpecFile::file("/usr/bin/fs-x", Vec::new(), mode, false).unwrap_err(),
            SpecRefusal::BadMode,
            "{mode:o}"
        );
    }
    assert!(SpecFile::file("/usr/bin/fs-x", Vec::new(), 0o755, false).is_ok());
    assert!(SpecFile::dir("/usr/share/freesynergy/x", 0o755).is_ok());
    assert_eq!(
        SpecFile::dir("/usr/share/freesynergy/x", 0o777).unwrap_err(),
        SpecRefusal::BadMode
    );
}

#[test]
fn a_place_must_be_an_absolute_path_of_plain_parts() {
    for bad in [
        "usr/bin/x",
        "/",
        "/usr//x",
        "/usr/./x",
        "/usr/../etc/x",
        "/usr/x\0y",
        "",
    ] {
        assert_eq!(
            SpecFile::file(bad, Vec::new(), 0o644, false).unwrap_err(),
            SpecRefusal::BadPlace,
            "{bad:?}"
        );
    }
}

#[test]
fn only_the_install_roots_are_places_a_package_may_fill() {
    for bad in [
        "/tmp/x",
        "/var/tmp/x",
        "/dev/x",
        "/run/x",
        "/proc/x",
        "/sys/x",
        "/etc/ld.so.preload",
        "/etc/sudoers.d/x",
        "/etc/cron.d/x",
        "/etc/systemd/system/x.service",
        "/etc/passwd",
        "/usr/lib/systemd/system/x",
        "/usr/sbin/x",
        "/root/.ssh/authorized_keys",
        "/boot/x",
        "/var/lib/x",
        "/home/x",
        "/lib/x",
        "/opt/x",
        "/usr/bin",
        "/usr/share",
        "/etc/freesynergy",
        "/usr/binx/y",
        "/etc/freesynergyx/y",
        // the rest of /usr/share holds code and policy that run as root or in every shell (Advisor3 M1)
        "/usr/share/polkit-1/rules.d/50-evil.rules",
        "/usr/share/dbus-1/system.d/evil.conf",
        "/usr/share/dbus-1/system-services/evil.service",
        "/usr/share/bash-completion/completions/ls",
        "/usr/share/X11/xorg.conf.d/evil.conf",
        "/usr/share/freesynergyx/y",
        // a name that is not ours in a folder that takes only our names
        "/usr/bin/ls",
        "/usr/bin/sh",
        "/usr/share/applications/evil.desktop",
        "/usr/share/sounds/other/x.opus",
        "/usr/share/sounds/freesynergyx/x.opus",
    ] {
        assert_eq!(
            SpecFile::file(bad, Vec::new(), 0o644, false).unwrap_err(),
            SpecRefusal::ForbiddenPlace,
            "{bad}"
        );
        assert_eq!(
            SpecFile::dir(bad, 0o755).unwrap_err(),
            SpecRefusal::ForbiddenPlace,
            "{bad}"
        );
    }
    for ok in [
        "/usr/bin/fs-x",
        "/usr/libexec/freesynergy/modules/m/service",
        "/usr/share/freesynergy/x",
        "/usr/share/applications/net.freesynergy.Demo.desktop",
        "/usr/share/licenses/p/LICENSE",
        "/usr/share/sounds/freesynergy-set/a.opus",
        "/etc/freesynergy/x.conf",
    ] {
        assert!(SpecFile::file(ok, Vec::new(), 0o644, false).is_ok(), "{ok}");
    }
}

#[test]
fn a_link_target_is_relative_and_never_climbs() {
    for bad in ["/etc/passwd", "../x", "a/../b", "", "a//b", "./a", "a\0b"] {
        assert_eq!(
            Link::new("/usr/bin/fs-x", bad).unwrap_err(),
            SpecRefusal::BadLinkTarget,
            "{bad:?}"
        );
    }
    assert!(Link::new("/usr/bin/fs-x", "fs-starter").is_ok());
    assert!(Link::new("/usr/bin/fs-x", "sub/y").is_ok());
    assert_eq!(
        Link::new("/tmp/x", "y").unwrap_err(),
        SpecRefusal::ForbiddenPlace
    );
}

#[test]
fn a_link_must_point_into_the_package_or_at_the_written_out_list() {
    let file = SpecFile::file("/usr/share/freesynergy/fs-demo/a", vec![1], 0o644, false).unwrap();
    let dir = SpecFile::dir("/usr/share/freesynergy/fs-demo", 0o755).unwrap();
    // beside the link, a file the package holds
    let own = Link::new("/usr/share/freesynergy/fs-demo/b", "a").unwrap();
    assert!(
        spec(vec![dir.clone(), file.clone()], vec![own])
            .check()
            .is_ok()
    );
    // the command link at the starter is on the list
    let command = Link::new("/usr/bin/fs-demo", "fs-starter").unwrap();
    assert!(
        spec(vec![dir.clone(), file.clone()], vec![command])
            .check()
            .is_ok()
    );
    // a link at something the package does not hold
    let out = Link::new("/usr/bin/fs-evil", "sh").unwrap();
    assert_eq!(
        spec(vec![dir, file], vec![out]).check().unwrap_err(),
        SpecRefusal::LinkLeavesThePackage
    );
}

#[test]
fn two_parts_on_one_place_or_a_part_below_a_file_clash() {
    let a = SpecFile::file("/usr/share/freesynergy/x", vec![1], 0o644, false).unwrap();
    let again = SpecFile::file("/usr/share/freesynergy/x", vec![2], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![a.clone(), again], vec![]).check().unwrap_err(),
        SpecRefusal::Clash
    );
    let below = SpecFile::file("/usr/share/freesynergy/x/y", vec![1], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![a, below], vec![]).check().unwrap_err(),
        SpecRefusal::Clash
    );
    let link = Link::new("/usr/share/freesynergy/z", "x").unwrap();
    let under_link = SpecFile::file("/usr/share/freesynergy/z/q", vec![1], 0o644, false).unwrap();
    assert_eq!(
        spec(vec![under_link], vec![link]).check().unwrap_err(),
        SpecRefusal::Clash
    );
}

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
fn a_place_or_link_target_cannot_hold_what_a_text_form_reads_as_more_than_a_name() {
    // control characters (a line break could end a line of a files list and start a scriptlet), the bidirectional and zero-width marks,
    // `%` macros, glob characters, quotes, backslash
    let classes = [
        "\n", "\r", "\t", "\u{1b}", "\0", "\u{202E}", "\u{2066}", "\u{200B}", "\u{2028}",
        "\u{FEFF}", "%", "*", "?", "[", "]", "{", "}", "\"", "'", "`", "\\",
    ];
    for c in classes {
        let place = format!("/usr/share/freesynergy/a{c}b");
        assert_eq!(
            SpecFile::file(&place, Vec::new(), 0o644, false).unwrap_err(),
            SpecRefusal::BadPlace,
            "{c:?} in a file place"
        );
        assert_eq!(
            SpecFile::dir(&place, 0o755).unwrap_err(),
            SpecRefusal::BadPlace,
            "{c:?} in a folder place"
        );
        assert_eq!(
            Link::new(&place, "x").unwrap_err(),
            SpecRefusal::BadPlace,
            "{c:?} in a link place"
        );
        assert_eq!(
            Link::new("/usr/bin/fs-x", &format!("a{c}b")).unwrap_err(),
            SpecRefusal::BadLinkTarget,
            "{c:?} in a link target"
        );
    }
    // a plain name with a dash, dot, underscore, plus, tilde, at sign and colon stays
    assert!(
        SpecFile::file(
            "/usr/share/freesynergy/a-b_c.d+e~f@g:h",
            Vec::new(),
            0o644,
            false
        )
        .is_ok()
    );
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
