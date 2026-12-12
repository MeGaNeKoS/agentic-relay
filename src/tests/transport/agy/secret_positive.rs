use crate::transport::agy::secret::{get_or_create_secret_at, read_secret_from};

#[test]
fn creates_new_secret_when_file_absent_and_reuses_it() {
    let dir = tempfile::tempdir().unwrap();
    let secret_file = dir.path().join("agy-csrf.token");

    let created = get_or_create_secret_at(&secret_file).unwrap();
    assert!(!created.is_empty());

    let read_back = read_secret_from(&secret_file).unwrap();
    assert_eq!(created, read_back);

    let second_call = get_or_create_secret_at(&secret_file).unwrap();
    assert_eq!(created, second_call);
}
