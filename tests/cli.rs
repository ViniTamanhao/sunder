use std::process::Command;

#[test]
fn status_distinguishes_expected_denials_from_failures() {
    let binary = env!("CARGO_BIN_EXE_sunder");
    for flag in ["--revoke-grant", "--remove-binding"] {
        assert!(
            Command::new(binary)
                .args(["demo", flag])
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    assert!(
        !Command::new(binary)
            .arg("invalid")
            .output()
            .unwrap()
            .status
            .success()
    );
    let empty = tempfile::tempdir().unwrap();
    let failure = Command::new(binary)
        .current_dir(empty.path())
        .arg("demo")
        .output()
        .unwrap();
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("build guests"));
}
