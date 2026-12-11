//! groups — print the group memberships of a user.
#![forbid(unsafe_code)]

use std::fs;
use std::io;

fn status_ids() -> io::Result<(u32, u32, Vec<u32>)> {
    let status = fs::read_to_string("/proc/self/status")?;
    let mut uid = 0;
    let mut gid = 0;
    let mut groups = Vec::new();
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            uid = rest
                .split_whitespace()
                .next()
                .unwrap_or("0")
                .parse()
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("Gid:") {
            gid = rest
                .split_whitespace()
                .next()
                .unwrap_or("0")
                .parse()
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("Groups:") {
            groups = rest
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
        }
    }
    Ok((uid, gid, groups))
}

fn passwd_entry(user: &str) -> Option<(u32, u32)> {
    let pw = fs::read_to_string("/etc/passwd").ok()?;
    for line in pw.lines() {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 4 && f[0] == user {
            return Some((f[2].parse().ok()?, f[3].parse().ok()?));
        }
    }
    None
}

pub fn current_user() -> io::Result<String> {
    let status = fs::read_to_string("/proc/self/status")?;
    // uid -> name via passwd
    let uid: u32 = status
        .lines()
        .find_map(|l| l.strip_prefix("Uid:"))
        .and_then(|r| r.split_whitespace().next())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let pw = fs::read_to_string("/etc/passwd")?;
    for line in pw.lines() {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 3 && f[2].parse::<u32>().ok() == Some(uid) {
            return Ok(f[0].to_string());
        }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "no user name"))
}

fn group_name(gid: u32) -> Option<String> {
    let g = fs::read_to_string("/etc/group").ok()?;
    for line in g.lines() {
        let f: Vec<&str> = line.split(':').collect();
        if f.len() >= 3 && f[2].parse::<u32>().ok() == Some(gid) {
            return Some(f[0].to_string());
        }
    }
    None
}

/// Group names for the current user (primary first, then supplementary,
/// deduplicated, /etc/group order for memberships).
pub fn groups_of_current() -> io::Result<Vec<String>> {
    let user = current_user()?;
    let (_uid, gid, supp) = status_ids()?;
    let mut out: Vec<String> = Vec::new();
    if let Some(n) = group_name(gid) {
        out.push(n);
    }
    // supplementary groups from /etc/group membership lists
    if let Ok(grp) = fs::read_to_string("/etc/group") {
        for line in grp.lines() {
            let f: Vec<&str> = line.split(':').collect();
            if f.len() >= 4 && f[3].split(',').any(|m| m == user) {
                if let Some(n) = group_name(f[2].parse().unwrap_or(0)) {
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
            }
        }
    }
    // also include kernel-reported supplementary gids not found via /etc/group
    for g in supp {
        if let Some(n) = group_name(g) {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    Ok(out)
}

/// Groups for an arbitrary user name.
pub fn groups_of_user(user: &str) -> io::Result<Vec<String>> {
    let (_u, gid, _s) = status_ids()?;
    let _ = gid;
    let (_uid, pgid) = passwd_entry(user)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such user"))?;
    let mut out: Vec<String> = Vec::new();
    if let Some(n) = group_name(pgid) {
        out.push(n);
    }
    if let Ok(grp) = fs::read_to_string("/etc/group") {
        for line in grp.lines() {
            let f: Vec<&str> = line.split(':').collect();
            if f.len() >= 4 && f[3].split(',').any(|m| m == user) {
                if let Some(n) = group_name(f[2].parse().unwrap_or(0)) {
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
            }
        }
    }
    Ok(out)
}
