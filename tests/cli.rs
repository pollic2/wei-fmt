use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_weifmt"))
        .args(args)
        .output()
        .expect("weifmt should run")
}

#[test]
fn formats_single_amount() {
    let output = run(&["1234500000000000000"]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1.2345\n");
}

#[test]
fn formats_multiple_amounts() {
    let output = run(&["1", "1000000000000000000"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "0.000000000000000001\n1\n"
    );
}

#[test]
fn reports_invalid_input() {
    let output = run(&["12x"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid digit at byte 2"));
}

#[test]
fn reports_negative_input() {
    let output = run(&["-5"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("wei value cannot be negative"));
}

#[test]
fn missing_argument_shows_usage() {
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage: weifmt"));
}
