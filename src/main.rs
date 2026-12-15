// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `groups` port — faithful to GNU coreutils
//! groups(1): permuting getopt_long with an empty optstring (only
//! --help/--version), per-operand "no such user" diagnostics, and the
//! print_group_list engine.

use sigmaos_groups::*;
use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

const PROG_FALLBACK: &str = "groups";

fn argv0() -> String {
    std::env::args()
        .next()
        .unwrap_or_else(|| PROG_FALLBACK.to_string())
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

fn usage(status: i32) -> ! {
    let prog = argv0();
    if status != 0 {
        // emit_try_help(): no program-name prefix on the Try line.
        eprintln!("Try '{prog} --help' for more information.");
    } else {
        print!(
            "Usage: {prog} [OPTION]... [USERNAME]...\n\
             Print group memberships for each USERNAME or, if no USERNAME is specified, for\n\
             the current process (which may differ if the groups database has changed).\n\
             \x20     --help        display this help and exit\n\
             \x20     --version     output version information and exit\n\
             \n\
             GNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n\
             Full documentation <https://www.gnu.org/software/coreutils/groups>\n\
             or available locally via: info '(coreutils) groups invocation'\n"
        );
        let _ = std::io::stdout().flush();
    }
    std::process::exit(status);
}

/// permuting getopt_long(argc, argv, "", longopts={help,version})
/// Returns operand indices in order.
fn parse_args(args: &[OsString]) -> Vec<usize> {
    let mut operands = Vec::new();
    let mut i = 0;
    let mut end_opts = false;
    while i < args.len() {
        let a = args[i].to_string_lossy().into_owned();
        if end_opts || !a.starts_with('-') || a == "-" {
            operands.push(i);
            i += 1;
            continue;
        }
        if a == "--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if let Some(long) = a.strip_prefix("--") {
            let (name, attached) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v)),
                None => (long, None),
            };
            let matches: Vec<&str> = ["help", "version"]
                .iter()
                .copied()
                .filter(|n| n.starts_with(name))
                .collect();
            let lo = if matches.len() == 1 {
                matches[0]
            } else if matches.is_empty() {
                eprintln!("{}: unrecognized option '--{long}'", argv0());
                usage(1);
            } else {
                let list = matches
                    .iter()
                    .map(|n| format!("'--{n}'"))
                    .collect::<Vec<_>>()
                    .join(" ");
                eprintln!(
                    "{}: option '--{long}' is ambiguous; possibilities: {list}",
                    argv0()
                );
                usage(1);
            };
            match lo {
                "help" => {
                    if attached.is_some() {
                        eprintln!("{}: option '--help' doesn't allow an argument", argv0());
                        usage(1);
                    }
                    usage(0);
                }
                "version" => {
                    if attached.is_some() {
                        eprintln!("{}: option '--version' doesn't allow an argument", argv0());
                        usage(1);
                    }
                    print!("{}", version());
                    let _ = std::io::stdout().flush();
                    std::process::exit(0);
                }
                _ => unreachable!(),
            }
        } else {
            // short option cluster; optstring is empty -> first char errors
            let c = a[1..].chars().next().unwrap();
            eprintln!("{}: invalid option -- '{c}'", argv0());
            usage(1);
        }
    }
    operands
}

fn main() -> ExitCode {
    set_prog_name(&argv0());
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let operands = parse_args(&args);

    let mut ok = true;
    if operands.is_empty() {
        // No arguments: current process group set.
        let ruid = unsafe { libc::getuid() };
        let egid = unsafe { libc::getegid() };
        let rgid = unsafe { libc::getgid() };
        if !print_group_list(None, ruid, rgid, egid) {
            ok = false;
        }
        println!();
    } else {
        for &idx in &operands {
            let name = args[idx].to_string_lossy().into_owned();
            match xgetpwnam(&name) {
                Some((ruid, pw_gid)) => {
                    print!("{name} : ");
                    let _ = std::io::stdout().flush();
                    if !print_group_list(Some(&name), ruid, pw_gid, pw_gid) {
                        ok = false;
                    }
                    println!();
                }
                None => {
                    eprintln!("{}: {}: no such user", argv0(), quote_name(&name));
                    ok = false;
                }
            }
        }
    }
    ExitCode::from(if ok { 0 } else { EXIT_FAILURE } as u8)
}
