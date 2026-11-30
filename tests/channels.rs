use std::path::Path;
use std::process::Command;

#[test]
fn channels_runs_natively_and_includes_the_cached_update_notice() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/update-notice");
    let output = Command::new(env!("CARGO_BIN_EXE_agent-reach"))
        .args(["--verbose", "channels", "--extra"])
        .env("HOME", fixture)
        .env("PATH", "")
        .env_remove("PYTHONIOENCODING")
        .env_remove("RUST_ANYTHING_FALLBACK_LOG")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        include_bytes!("fixtures/update-notice.stdout")
    );
}

#[test]
fn unavailable_commands_exit_cleanly() {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-reach"))
        .args(["github", "search", "rust"])
        .env("PATH", "")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        output.stderr,
        b"agent-reach: command \"github\" is unavailable. Run `agent-reach help`.\n"
    );
}
