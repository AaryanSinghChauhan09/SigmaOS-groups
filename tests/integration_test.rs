use pretty_assertions::assert_eq;
use sigmaos_groups::{current_ids, errno_str, lookup_user, print_group_list, quote_locale};
use std::ffi::CString;

#[test]
fn lookup_user_finds_root() {
    // Arrange / Act
    let ids = lookup_user(b"root");
    // Assert
    assert_eq!(ids, Some((0, 0)));
}

#[test]
fn lookup_user_missing_returns_none() {
    // Arrange / Act / Assert
    assert_eq!(lookup_user(b"sigmaos_no_such_user_xyz"), None);
}

#[test]
fn print_group_list_current_has_output() {
    // Arrange
    let (ruid, rgid, egid) = current_ids();
    // Act
    let r = print_group_list(None, ruid, rgid, egid);
    // Assert
    assert!(r.ok);
    assert!(!r.out.is_empty());
    assert!(r.out.contains(&b' '));
}

#[test]
fn print_group_list_named_user_prefix_free() {
    // Arrange
    let ids = lookup_user(b"root").unwrap();
    // Act
    let r = print_group_list(Some(b"root"), ids.0, ids.1, ids.1);
    // Assert — the group list body never carries the "user :" prefix
    // (main() prints that itself).
    assert!(!r.out.starts_with(b"root :"));
    assert!(!r.out.windows(3).any(|w| w == b" : "));
}

#[test]
fn errno_str_matches_strerror() {
    // Arrange / Act / Assert
    assert_eq!(errno_str(libc::ENOENT), b"No such file or directory");
}

#[test]
fn quote_locale_wraps_name() {
    // Arrange / Act / Assert — locale style always quotes.
    let q = quote_locale(b"name");
    assert!(q.len() > b"name".len());
}

#[test]
fn cstr_helper_rejects_nul_free_names() {
    // Arrange / Act / Assert — lookup with embedded NUL is not
    // reachable from argv, but CString::new semantics hold.
    assert!(CString::new(b"ok").is_ok());
    assert!(CString::new(b"a\0b").is_err());
}
