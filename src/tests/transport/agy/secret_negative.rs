use crate::transport::agy::secret::{get_or_create_secret_at, read_secret_from};

#[test]
fn fails_when_secret_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let secret_file = dir.path().join("agy-csrf.token");
    std::fs::write(&secret_file, "  \n").unwrap();

    let err = read_secret_from(&secret_file).unwrap_err();
    assert!(err.to_string().contains("is empty"), "{err:#}");

    let err_create = get_or_create_secret_at(&secret_file).unwrap_err();
    assert!(err_create.to_string().contains("is empty"), "{err_create:#}");
}

#[test]
fn fails_when_secret_file_is_missing_on_read() {
    let dir = tempfile::tempdir().unwrap();
    let absent = dir.path().join("absent.token");
    assert!(read_secret_from(&absent).is_err());
}
