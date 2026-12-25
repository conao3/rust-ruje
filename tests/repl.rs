use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ruje"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn clean_eof_or_comment_only_input_is_silent() {
    for input in ["", "; comment\n , "] {
        let result = run(input);
        assert!(result.status.success());
        assert!(result.stdout.is_empty());
        assert!(result.stderr.is_empty());
    }
}

#[test]
fn prints_multiple_multiline_forms_once_without_evaluating() {
    let result = run("42 [α ; continue\n:name \"雪\"] (+ 1 2)\n\"first\nsecond\"");
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "42\n[α :name \"雪\"]\n(+ 1 2)\n\"first\\nsecond\"\n"
    );
    assert!(result.stderr.is_empty());
}

#[test]
fn reports_an_error_but_continues_with_the_next_line() {
    let result = run("([)]\n:next\n");
    assert!(!result.status.success());
    assert_eq!(result.stdout, b":next\n");
    assert_eq!(result.stderr, b"Error: 1:3: expected ']', found ')'\n");
}

#[test]
fn reports_unfinished_input_once_at_eof() {
    let result = run("[1\n");
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert_eq!(
        result.stderr,
        b"Error: 1:1: expected ']' before end of input\n"
    );
}

#[test]
fn preserves_input_positions_across_recovery_and_multiline_reads() {
    let result = run("ok\r\n]\r\n雪 [\r\n1\r\n");
    assert!(!result.status.success());
    assert_eq!(result.stdout, "ok\n雪\n".as_bytes());
    assert_eq!(
        result.stderr,
        b"Error: 2:1: unexpected ']'\nError: 3:3: expected ']' before end of input\n"
    );
}
