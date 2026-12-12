use super::*;

#[test]
fn a_file_written_after_the_wait_began_ends_it_well_before_the_timeout() {
    let dir = tempfile::tempdir().unwrap();
    let process = WatchedProcess::open(std::process::id()).unwrap().unwrap();
    let target = dir.path().join("cli-1.log");

    let writer = {
        let target = target.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            std::fs::write(target, "ready").unwrap();
        })
    };

    let started = Instant::now();
    let content = wait_until(dir.path(), &process, Duration::from_secs(30), || Ok(std::fs::read_to_string(&target).ok().filter(|text| !text.is_empty()))).unwrap();

    writer.join().unwrap();
    assert_eq!(content, "ready");
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn a_condition_already_true_returns_without_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let process = WatchedProcess::open(std::process::id()).unwrap().unwrap();

    let value = wait_until(dir.path(), &process, Duration::from_secs(30), || Ok(Some(7))).unwrap();

    assert_eq!(value, 7);
}
