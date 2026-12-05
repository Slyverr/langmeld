//! The corpus, the stages and the example programs, through the `mill` program.

#![cfg(not(target_arch = "wasm32"))]

use assert_cmd::Command;

fn mill(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_mill"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("mill runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn the_corpus_and_the_stages_pass() {
    for args in [
        &["test"][..],
        &["test", "--stage", "ir"],
        &["test", "--stage", "output"],
    ] {
        let (code, out, err) = mill(args);
        assert_eq!(code, 0, "{args:?}: {out}{err}");
    }
}

#[test]
fn a_program_uses_the_records_and_functions_of_another_file() {
    let (code, out, err) = mill(&["run", "examples/main.mill"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("total area: 22\n"), "{out}");
    assert!(out.ends_with("5! = 120\n"), "{out}");
}

#[test]
fn type_problems_are_reported_in_the_file_that_has_them() {
    let (code, _, err) = mill(&["check", "examples"]);
    assert_eq!(code, 1);
    for code in ["MILL001", "MILL002", "MILL005", "LM-B001"] {
        assert!(err.contains(code), "{code}: {err}");
    }
    assert!(!err.contains("hello.mill"), "{err}");
}
