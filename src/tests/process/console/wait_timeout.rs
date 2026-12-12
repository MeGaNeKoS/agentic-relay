use super::*;

#[test]
fn nothing_changing_before_the_timeout_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let process = WatchedProcess::open(std::process::id()).unwrap().unwrap();

    let err = wait_until::<()>(dir.path(), &process, Duration::from_millis(300), || Ok(None)).unwrap_err();

    assert!(err.to_string().contains("no awaited change within"), "{err:#}");
}
