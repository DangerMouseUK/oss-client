//! `oss-client --version`, run as a program: it prints its name and version and
//! leaves, without reading a settings file, opening a window or connecting.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn version_prints_one_line_and_starts_nothing() {
    // Every folder the client keeps its files in points here, so anything it
    // made would show; it should make nothing.
    let scratch =
        std::env::temp_dir().join(format!("oss-client-version-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("scratch folder");

    let mut child = Command::new(env!("CARGO_BIN_EXE_oss-client"))
        .arg("--version")
        .env("APPDATA", &scratch)
        .env("LOCALAPPDATA", &scratch)
        .env("HOME", &scratch)
        .env("XDG_CONFIG_HOME", &scratch)
        .env("XDG_CACHE_HOME", &scratch)
        .env("XDG_DATA_HOME", &scratch)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start oss-client");

    // A client that started the game instead would not leave by itself.
    let deadline = Instant::now() + Duration::from_secs(30);
    while child.try_wait().expect("wait for oss-client").is_none() {
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("oss-client --version was still running after 30 seconds");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let out = child.wait_with_output().expect("oss-client output");

    assert!(out.status.success(), "exit status {:?}", out.status);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        format!("oss-client {}\n", env!("CARGO_PKG_VERSION"))
    );
    // Starting up logs its lines on standard error; there should be none.
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    let made: Vec<_> = std::fs::read_dir(&scratch)
        .expect("read scratch folder")
        .collect();
    assert!(made.is_empty(), "it made files: {made:?}");
    let _ = std::fs::remove_dir_all(&scratch);
}
