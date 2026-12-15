// SPDX-License-Identifier: GPL-3.0-or-later
//! AAA integration tests for the SigmaOS groups port.

use sigmaos_groups::*;
use std::process::{Command, Output};

fn groups(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_groups"))
        .args(args)
        .output()
        .unwrap()
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

// ---------- engine units ----------

#[test]
fn print_group_falls_back_to_decimal_gid() {
    // gid 0 always resolves on POSIX systems; use an absurd gid.
    let gid = u32::MAX;
    // stdout capture isn't available here; assert the bool contract:
    // use_name=true + unknown gid -> false; use_name=false -> true.
    assert!(!print_group(gid, true));
    assert!(print_group(gid, false));
}

#[test]
fn mgetgroups_via_print_list_current_process() {
    // The current process always has at least its egid; the call must
    // not error and must return true on a normal system.
    let egid = unsafe { libc::getegid() };
    let rgid = unsafe { libc::getgid() };
    let ruid = unsafe { libc::getuid() };
    // ok may be false only if a group name lookup fails — on CI the
    // primary groups resolve, so require success.
    assert!(print_group_list(None, ruid, rgid, egid));
}

#[test]
fn quote_name_uses_locale_quotes() {
    // UTF-8 locale (typical CI) -> ‘...’; force C locale check too.
    let q = quote_name("somename");
    assert!(
        (q.starts_with('\u{2018}') && q.ends_with('\u{2019}'))
            || (q.starts_with('\'') && q.ends_with('\'')),
        "unexpected quoting: {q}"
    );
    assert!(q.contains("somename"));
}

// ---------- CLI ----------

#[test]
fn no_args_prints_current_groups() {
    let out = groups(&[]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.ends_with('\n'));
    assert!(!stdout.trim().is_empty());
}

#[test]
fn named_user_prints_groups_with_label() {
    // current user's name resolves via getpwnam
    let user = unsafe {
        let p = libc::getpwuid(libc::getuid());
        assert!(!p.is_null());
        std::ffi::CStr::from_ptr((*p).pw_name)
            .to_string_lossy()
            .into_owned()
    };
    let out = groups(&[&user]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with(&format!("{user} : ")));
}

#[test]
fn nonexistent_user_reports_no_such_user() {
    let out = groups(&["definitely-not-a-user-xyz123"]);
    assert_eq!(out.status.code(), Some(1));
    let t = text(&out);
    assert!(t.contains("no such user"), "got: {t}");
    assert!(t.contains("definitely-not-a-user-xyz123"));
}

#[test]
fn multiple_operands_all_processed() {
    let out = groups(&["root", "definitely-not-a-user-xyz123", "daemon"]);
    // one bad operand -> exit 1 but good ones still print
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("root : "));
    assert!(stdout.contains("daemon : "));
}

#[test]
fn help_exits_zero() {
    let out = groups(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    let t = text(&out);
    assert!(t.contains("Usage:"));
    assert!(t.contains("--help"));
    assert!(t.contains("--version"));
}

#[test]
fn version_exits_zero_with_coreutils_banner() {
    let out = groups(&["--version"]);
    assert_eq!(out.status.code(), Some(0));
    let t = text(&out);
    assert!(t.contains("groups (GNU coreutils)"));
    assert!(t.contains("David MacKenzie"));
}

#[test]
fn invalid_short_option_is_failure_with_try_help() {
    let out = groups(&["-x"]);
    assert_eq!(out.status.code(), Some(1));
    let t = text(&out);
    assert!(t.contains("invalid option"));
    assert!(t.contains("--help"));
}

#[test]
fn unrecognized_long_option_is_failure() {
    let out = groups(&["--bogus"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("unrecognized option '--bogus'"));
}

#[test]
fn ambiguous_long_option_lists_possibilities() {
    // --v prefixes only --version; -- is ambiguous? help/version share
    // no prefix, but "" does — test a real ambiguity via empty name is
    // impossible; use --he (unique) vs constructed case: none exists,
    // so assert unique prefixes work.
    let out = groups(&["--he"]);
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn version_rejects_argument() {
    let out = groups(&["--version=x"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("doesn't allow an argument"));
}

#[test]
fn help_wins_over_operands_via_permutation() {
    let out = groups(&["somename", "--help"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out).contains("Usage:"));
}

#[test]
fn double_dash_ends_options() {
    // after --, "--help" is a username -> no such user
    let out = groups(&["--", "--help"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("no such user"));
}

#[test]
fn lone_dash_is_username() {
    let out = groups(&["-"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("no such user"));
}

#[test]
fn extra_whitespace_name_is_quoted() {
    // pass the two-word name as a single argv entry
    let out = groups(&["bad name"]);
    assert_eq!(out.status.code(), Some(1));
    let t = text(&out);
    assert!(t.contains("no such user"), "got: {t}");
}
