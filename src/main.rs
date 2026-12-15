// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `groups` port — faithful to GNU coreutils
//! groups: getopt_long "" (permuting, --help/--version only),
//! getpwnam-based USERNAME operands, print_group_list output
//! ("user : g1 g2" or bare list for the current process), and
//! locale-quoted diagnostics.
#![forbid(unsafe_code)]

use sigmaos_groups::{current_ids, lc_messages_is_en, lookup_user, print_group_list, quote_locale};
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn prog() -> Vec<u8> {
    env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"groups".to_vec())
}

fn usage_full(p: &[u8], en_locale: bool) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" [OPTION]... [USERNAME]...\nPrint group memberships for each USERNAME or, if no USERNAME is specified, for\nthe current process (which may differ if the groups database has changed).\n      --help        display this help and exit\n      --version     output version information and exit\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n");
    if !en_locale {
        v.extend_from_slice(
            b"Report any translation bugs to <https://translationproject.org/team/>\n",
        );
    }
    v.extend_from_slice(b"Full documentation <https://www.gnu.org/software/coreutils/groups>\nor available locally via: info '(coreutils) groups invocation'\n");
    v
}

fn version() -> &'static str {
    "groups (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by David MacKenzie and James Youngman.\n"
}

fn try_help(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"Try '");
    out.extend_from_slice(p);
    out.extend_from_slice(b" --help' for more information.\n");
    out
}

fn opt_error(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    let _ = err.write_all(&try_help(p));
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();

    const LNAME: [&str; 2] = ["help", "version"];

    let mut operands: Vec<&[u8]> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == b"--" {
            operands.extend(args[i + 1..].iter().map(|x| x.as_slice()));
            break;
        }
        if a.len() >= 2 && a[0] == b'-' && a[1] == b'-' {
            let rest = &a[2..];
            let eqpos = rest.iter().position(|&b| b == b'=');
            let name = match eqpos {
                Some(pos) => &rest[..pos],
                None => rest,
            };
            let chosen = if let Some(k) = LNAME.iter().position(|n| n.as_bytes() == name) {
                Some(k)
            } else {
                let m: Vec<usize> = LNAME
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.as_bytes().starts_with(name))
                    .map(|(i, _)| i)
                    .collect();
                if m.len() == 1 {
                    Some(m[0])
                } else if m.is_empty() {
                    None
                } else {
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"option '--");
                    msg.extend_from_slice(rest);
                    msg.extend_from_slice(b"' is ambiguous; possibilities: ");
                    for (j, &idx) in m.iter().enumerate() {
                        if j > 0 {
                            msg.push(b' ');
                        }
                        msg.extend_from_slice(b"'--");
                        msg.extend_from_slice(LNAME[idx].as_bytes());
                        msg.push(b'\'');
                    }
                    return opt_error(&p, &msg);
                }
            };
            let k = match chosen {
                Some(k) => k,
                None => {
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"unrecognized option '--");
                    msg.extend_from_slice(rest);
                    msg.push(b'\'');
                    return opt_error(&p, &msg);
                }
            };
            if eqpos.is_some() {
                let mut msg = Vec::new();
                msg.extend_from_slice(b"option '--");
                msg.extend_from_slice(LNAME[k].as_bytes());
                msg.extend_from_slice(b"' doesn't allow an argument");
                return opt_error(&p, &msg);
            }
            let mut out = io::stdout().lock();
            if k == 0 {
                let _ = out.write_all(&usage_full(&p, lc_messages_is_en()));
            } else {
                let _ = out.write_all(version().as_bytes());
            }
            return ExitCode::SUCCESS;
        }
        if a.len() >= 2 && a[0] == b'-' {
            let c = a[1];
            let mut msg = Vec::new();
            msg.extend_from_slice(b"invalid option -- '");
            msg.push(c);
            msg.push(b'\'');
            return opt_error(&p, &msg);
        }
        operands.push(a.as_slice());
        i += 1;
    }

    let mut ok = true;
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();

    if operands.is_empty() {
        let (ruid, rgid, egid) = current_ids();
        let r = print_group_list(None, ruid, rgid, egid);
        let _ = out.write_all(&r.out);
        let _ = out.write_all(b"\n");
        let _ = err.write_all(&r.err);
        ok = r.ok;
    } else {
        for name in &operands {
            match lookup_user(name) {
                None => {
                    let _ = err.write_all(&p);
                    let _ = err.write_all(b": ");
                    let _ = err.write_all(&quote_locale(name));
                    let _ = err.write_all(b": no such user\n");
                    ok = false;
                }
                Some((ruid, gid)) => {
                    let _ = out.write_all(name);
                    let _ = out.write_all(b" : ");
                    let r = print_group_list(Some(name), ruid, gid, gid);
                    let _ = out.write_all(&r.out);
                    let _ = out.write_all(b"\n");
                    let _ = err.write_all(&r.err);
                    if !r.ok {
                        ok = false;
                    }
                }
            }
        }
    }
    let _ = out.flush();
    let _ = err.flush();
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
