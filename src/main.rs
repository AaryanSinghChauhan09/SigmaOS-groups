#![forbid(unsafe_code)]
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: groups [OPTION]... [USER]...\n\nPrint group memberships of USER, or of the current process.\n\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    let mut status = ExitCode::SUCCESS;
    if args.is_empty() {
        match sigmaos_groups::groups_of_current() {
            Ok(gs) => {
                let user = sigmaos_groups::current_user().unwrap_or_else(|_| "?".into());
                println!("{} {}", user, gs.join(" "));
            }
            Err(e) => {
                eprintln!("groups: {e}");
                status = ExitCode::from(1);
            }
        }
    } else {
        for u in &args {
            match sigmaos_groups::groups_of_user(u) {
                Ok(gs) => println!("{} {}", u, gs.join(" ")),
                Err(e) => {
                    eprintln!("groups: '{u}': {e}");
                    status = ExitCode::from(1);
                }
            }
        }
    }
    status
}
