use pretty_assertions::assert_eq;
use sigmaos_groups::{groups_of_current, groups_of_user};

#[test]
fn current_groups_nonempty() {
    let g = groups_of_current().unwrap();
    assert!(!g.is_empty());
}

#[test]
fn missing_user_errors() {
    assert!(groups_of_user("sigmaos_no_such_user_xyz").is_err());
}
