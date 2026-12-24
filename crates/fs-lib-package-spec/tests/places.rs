//! Pattern: none (test). The floors of one place and one mode: what a package must never install, and where.

use fs_lib_package_spec::{Link, SpecFile, SpecRefusal};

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
