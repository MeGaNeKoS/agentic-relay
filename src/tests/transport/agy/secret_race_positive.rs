use crate::transport::agy::secret::get_or_create_secret_at;

#[test]
fn concurrent_creators_all_end_up_with_the_one_stored_secret() {
    let dir = tempfile::tempdir().unwrap();
    let secret_file = dir.path().join("agy-csrf.token");
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let path = secret_file.clone();
            std::thread::spawn(move || get_or_create_secret_at(&path).unwrap())
        })
        .collect();

    let secrets: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();

    let stored = std::fs::read_to_string(&secret_file).unwrap();
    assert!(secrets.iter().all(|secret| secret == stored.trim()));
}
