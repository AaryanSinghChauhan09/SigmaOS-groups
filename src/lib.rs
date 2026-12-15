// SPDX-License-Identifier: GPL-3.0-or-later
//! Engine for the SigmaOS `groups` port — faithful to GNU coreutils
//! groups(1) + lib/group-list.c + lib/mgetgroups.c:
//! print_group_list / print_group / mgetgroups (getgrouplist path on
//! glibc) with byte-identical diagnostics.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

pub const EXIT_FAILURE: i32 = 1;

static PROG: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// program_name = argv[0] verbatim (gnulib set_program_name keeps the
/// full invocation string for diagnostics and usage).
pub fn set_prog_name(name: &str) {
    let _ = PROG.set(name.to_string());
}

fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("groups")
}

// ---------------------------------------------------------------------------
// FFI (libc passwd/group interfaces)
// ---------------------------------------------------------------------------

#[allow(non_camel_case_types)]
pub type gid_t = u32;
#[allow(non_camel_case_types)]
pub type uid_t = u32;

#[repr(C)]
pub struct passwd {
    pub pw_name: *mut c_char,
    pub pw_passwd: *mut c_char,
    pub pw_uid: uid_t,
    pub pw_gid: gid_t,
    pub pw_gecos: *mut c_char,
    pub pw_dir: *mut c_char,
    pub pw_shell: *mut c_char,
}

#[repr(C)]
pub struct group {
    pub gr_name: *mut c_char,
    pub gr_passwd: *mut c_char,
    pub gr_gid: gid_t,
    pub gr_mem: *mut *mut c_char,
}

mod ffi {
    use super::*;
    unsafe extern "C" {
        pub fn getpwnam(name: *const c_char) -> *mut passwd;
        pub fn getpwuid(uid: uid_t) -> *mut passwd;
        pub fn getgrgid(gid: gid_t) -> *mut group;
        pub fn getgrouplist(
            user: *const c_char,
            group: gid_t,
            groups: *mut gid_t,
            ngroups: *mut c_int,
        ) -> c_int;
        pub fn getgroups(size: c_int, list: *mut gid_t) -> c_int;
        pub fn strerror(errnum: c_int) -> *mut c_char;
        pub fn __errno_location() -> *mut c_int;
    }
}

fn errno() -> i32 {
    unsafe { *ffi::__errno_location() }
}

fn strerror(e: i32) -> String {
    unsafe {
        let p = ffi::strerror(e);
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

fn cstr_opt(p: *const c_char) -> Option<String> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
    }
}

/// xgetpwnam: getpwnam wrapper (static storage, used immediately).
pub fn xgetpwnam(name: &str) -> Option<(uid_t, gid_t)> {
    let c = CString::new(name).ok()?;
    let p = unsafe { ffi::getpwnam(c.as_ptr()) };
    if p.is_null() {
        None
    } else {
        unsafe { Some(((*p).pw_uid, (*p).pw_gid)) }
    }
}

/// getpwuid wrapper -> (name, uid, gid) or None.
pub fn getpwuid(uid: uid_t) -> Option<(String, uid_t, gid_t)> {
    let p = unsafe { ffi::getpwuid(uid) };
    if p.is_null() {
        None
    } else {
        unsafe { Some((cstr_opt((*p).pw_name)?, (*p).pw_uid, (*p).pw_gid)) }
    }
}

/// getgrgid -> group name or None.
pub fn getgrgid_name(gid: gid_t) -> Option<String> {
    let g = unsafe { ffi::getgrgid(gid) };
    if g.is_null() {
        None
    } else {
        unsafe { cstr_opt((*g).gr_name) }
    }
}

// ---------------------------------------------------------------------------
// mgetgroups (glibc getgrouplist path + getgroups fallback)
// ---------------------------------------------------------------------------

/// mgetgroups(username, gid) -> Vec<gid_t> or errno on failure.
/// Faithful to lib/mgetgroups.c with HAVE_GETGROUPLIST.
fn mgetgroups(username: Option<&str>, gid: gid_t) -> Result<Vec<gid_t>, i32> {
    if let Some(user) = username {
        // getgrouplist loop: start 10, grow on -1 with unchanged max
        let user_c = CString::new(user).map_err(|_| 22)?; // EINVAL-ish; can't happen
        let mut max: c_int = 10;
        let mut g: Vec<gid_t> = vec![0; max as usize];
        loop {
            let last = max;
            let mut n = max;
            let ng = unsafe { ffi::getgrouplist(user_c.as_ptr(), gid, g.as_mut_ptr(), &mut n) };
            if ng < 0 && n == last {
                max *= 2;
            } else {
                max = n;
            }
            if max < 0 {
                return Err(errno());
            }
            g.resize(max as usize, 0);
            if ng >= 0 {
                g.truncate(max as usize);
                return dedup_adjacent(g);
            }
        }
    }
    // getgroups path
    unsafe {
        let count = ffi::getgroups(0, std::ptr::null_mut());
        if count < 0 {
            let e = errno();
            if e == 38 {
                // ENOSYS: no supplemental group support -> [gid]
                if gid != u32::MAX {
                    return Ok(vec![gid]);
                }
                return Ok(vec![]);
            }
            return Err(e);
        }
        let mut max_n = count as usize;
        if max_n == 0 || gid != u32::MAX {
            max_n += 1;
        }
        let mut g: Vec<gid_t> = vec![0; max_n];
        let skip = if gid != u32::MAX { 1 } else { 0 };
        let ng = ffi::getgroups((max_n - skip) as c_int, g[skip..].as_mut_ptr());
        if ng < 0 {
            return Err(errno());
        }
        let mut ng = ng as usize;
        if gid != u32::MAX {
            g[0] = gid;
            ng += 1;
        }
        g.truncate(ng);
        dedup_adjacent(g)
    }
}

/// mgetgroups duplicate-reduction pass (verbatim algorithm).
fn dedup_adjacent(mut g: Vec<gid_t>) -> Result<Vec<gid_t>, i32> {
    if g.len() > 1 {
        let first = g[0];
        let mut out: Vec<gid_t> = Vec::with_capacity(g.len());
        out.push(g[0]);
        let mut ng = g.len();
        for &v in g[1..].iter() {
            if v == first || v == *out.last().unwrap() {
                ng -= 1;
            } else {
                out.push(v);
            }
        }
        let _ = ng;
        g = out;
    }
    Ok(g)
}

// ---------------------------------------------------------------------------
// print_group / print_group_list
// ---------------------------------------------------------------------------

fn gidtostr(gid: gid_t) -> String {
    gid.to_string()
}

/// print_group(): name via getgrgid, else decimal gid + diagnostic.
/// Returns false when the name lookup failed.
pub fn print_group(gid: gid_t, use_name: bool) -> bool {
    let mut s: Option<String> = None;
    if use_name {
        match getgrgid_name(gid) {
            Some(name) => s = Some(name),
            None => {
                eprintln!("{}: cannot find name for group ID {gid}", prog());
            }
        }
    }
    let ok = s.is_some() || !use_name;
    let out = s.unwrap_or_else(|| gidtostr(gid));
    print!("{out}");
    ok
}

/// print_group_list(username, ruid, rgid, egid, use_names, delim=' ')
pub fn print_group_list(username: Option<&str>, ruid: uid_t, rgid: gid_t, egid: gid_t) -> bool {
    let mut ok = true;
    // when username given: pwd = getpwuid(ruid); failure -> ok=false
    // (pwd only supplies pw_gid for xgetgroups, which equals rgid anyway
    //  since caller sets rgid=egid=pw_gid — but keep the lookup for parity)
    let _pwd_gid = if username.is_some() {
        match getpwuid(ruid) {
            Some((_, _, g)) => Some(g),
            None => {
                ok = false;
                None
            }
        }
    } else {
        None
    };

    if !print_group(rgid, true) {
        ok = false;
    }
    if egid != rgid {
        print!(" ");
        if !print_group(egid, true) {
            ok = false;
        }
    }

    let gid_arg = _pwd_gid.unwrap_or(egid);
    match mgetgroups(username, gid_arg) {
        Err(e) => {
            if let Some(u) = username {
                eprintln!(
                    "{}: failed to get groups for user {}: {}",
                    prog(),
                    quote_name(u),
                    strerror(e)
                );
            } else {
                eprintln!(
                    "{}: failed to get groups for the current process: {}",
                    prog(),
                    strerror(e)
                );
            }
            return false;
        }
        Ok(groups) => {
            for &g in &groups {
                if g != rgid && g != egid {
                    print!(" ");
                    if !print_group(g, true) {
                        ok = false;
                    }
                }
            }
        }
    }
    ok
}

/// quote() -> quotearg locale_quoting_style: ALWAYS wraps the name in
/// the locale's quote characters — ‘...’ under a UTF-8 locale,
/// '...' under C/POSIX. No inner escaping.
pub fn quote_name(s: &str) -> String {
    if utf8_locale() {
        format!("\u{2018}{s}\u{2019}")
    } else {
        format!("'{s}'")
    }
}

fn utf8_locale() -> bool {
    // nl_langinfo(CODESET) after setlocale(LC_CTYPE, "") — resolves
    // alias locales (e.g. LANG=en_IN -> UTF-8) like the reference.
    unsafe {
        libc::setlocale(libc::LC_CTYPE, c"".as_ptr());
        let cs = libc::nl_langinfo(libc::CODESET);
        if cs.is_null() {
            return false;
        }
        let s = std::ffi::CStr::from_ptr(cs).to_bytes();
        s.eq_ignore_ascii_case(b"UTF-8") || s.eq_ignore_ascii_case(b"UTF8")
    }
}
