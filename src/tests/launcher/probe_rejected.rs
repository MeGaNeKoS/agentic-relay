use super::*;

#[test]
fn probe_exit_two_names_the_flag_and_the_code() {
    let err = judge_probe(Some(2), "flag provided but not defined: -csrf_token\n").unwrap_err();
    assert_eq!(
        err.to_string(),
        "agy does not accept --csrf_token (exit 2): flag provided but not defined: -csrf_token"
    );
}
