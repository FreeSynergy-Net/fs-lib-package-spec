# Changelog

Version = tag.

## 0.0.1

- Working version, only lightly tested, may change. Written with AI help (Claude Sonnet 5.5).
- First slice (AI-written, Claude Sonnet 5.5, C15; Added): `PackageSpec` (with `SpecFile`, `Link`, `Req`, `ReqKind`, `Obsolete`) and the trait `PackageFormat`, moved from `fs-blueprint` (`rpm_spec.rs`, `package_format.rs`); `RpmSpec` is renamed `PackageSpec`.
- (24.12., Advisor1 N1/N3, Advisor3 MUST) `PackageSpec::check` holds ONE word floor for name, arch, version, release and every relation word (1 to 128 of `A-Za-z0-9+-._~:`, not starting with `-` or `.`); `PackageKind` (closed set) replaces the free word of `Obsolete::kind`; the places a package may fill are an ALLOW-list (`INSTALL_ROOTS`: `/usr/bin`, `/usr/libexec/freesynergy`, `/usr/share`, `/etc/freesynergy`), not a deny-list: `/etc/ld.so.preload`, `/etc/sudoers.d`, `/etc/cron.d`, `/etc/systemd`, `/usr/lib`, `/root`, `/boot`, `/var` and the temporary, device and run places are refused (row).
- (24.12., Advisor3 M1/K1) `INSTALL_ROOTS` is a table of `InstallRoot` (folder, the word the first part below it must start with, the reason): `/usr/bin` takes only `fs-` names; `/usr/share` is NOT a root as a whole but `freesynergy`, `licenses`, `applications` (only `net.freesynergy.` names) and `sounds` (only a `freesynergy` folder); rows refuse `/usr/share/polkit-1/rules.d`, `dbus-1/system.d`, `dbus-1/system-services`, `bash-completion`, `X11`, `/usr/bin/ls`, `/usr/bin/sh`.
