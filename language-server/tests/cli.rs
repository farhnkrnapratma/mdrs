//! Runs the built `mdrs-language-server` binary.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

const BINARY: &str = env!("CARGO_BIN_EXE_mdrs-language-server");

fn frame(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{body}", body.len())
}

#[test]
fn prints_the_version_and_help() {
    let version = Command::new(BINARY).arg("--version").output().expect("run");
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        env!("CARGO_PKG_VERSION")
    );
    let help = Command::new(BINARY).arg("--help").output().expect("run");
    assert!(String::from_utf8_lossy(&help.stdout).starts_with("Usage: mdrs-language-server"));
}

#[test]
fn rejects_other_transports() {
    let output = Command::new(BINARY)
        .arg("--socket=9000")
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("'--socket=9000'"));
}

#[test]
fn speaks_json_rpc_over_stdio() {
    let mut child = Command::new(BINARY)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn");
    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout"));
    let mut read = || {
        let mut length = 0;
        loop {
            let mut line = String::new();
            stdout.read_line(&mut line).expect("header");
            let line = line.trim();
            if line.is_empty() {
                break;
            }
            if let Some(value) = line.strip_prefix("Content-Length: ") {
                length = value.parse().expect("length");
            }
        }
        let mut body = vec![0; length];
        stdout.read_exact(&mut body).expect("body");
        String::from_utf8(body).expect("utf-8")
    };

    let messages = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///a.mdrs","languageId":"mdrs","version":1,"text":":::nope\n"}}}"#,
    ];
    for message in messages {
        stdin.write_all(frame(message).as_bytes()).expect("write");
    }
    assert!(read().contains("\"name\":\"mdrs-language-server\""));
    assert!(read().contains("Unknown directive ':::nope'"));
    for message in [
        r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ] {
        stdin.write_all(frame(message).as_bytes()).expect("write");
    }
    assert!(read().contains("\"id\":2"));
    drop(stdin);
    assert!(child.wait().expect("wait").success());
}

#[test]
fn answers_initialize_before_failing_on_a_closed_input() {
    let mut child = Command::new(BINARY)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    let message = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#;
    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all(frame(message).as_bytes()).expect("write");
    drop(stdin);
    let output = child.wait_with_output().expect("wait");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("\"capabilities\""));
}

#[test]
fn fails_when_the_handshake_breaks() {
    let mut child = Command::new(BINARY)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    drop(child.stdin.take());
    let output = child.wait_with_output().expect("wait");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("mdrs-language-server: "));
}
