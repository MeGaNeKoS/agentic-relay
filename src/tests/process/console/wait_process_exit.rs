use std::process::Command;

use super::*;

#[test]
fn the_process_exiting_ends_the_wait_with_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new("cmd").args(["/C", "exit", "0"]).spawn().unwrap();
    let process = WatchedProcess::open(child.id()).unwrap().unwrap();

    let started = Instant::now();
    let err = wait_until::<()>(dir.path(), &process, Duration::from_secs(30), || Ok(None)).unwrap_err();

    child.wait().unwrap();
    assert!(err.to_string().contains("exited before"), "{err:#}");
    assert!(started.elapsed() < Duration::from_secs(10));
}
