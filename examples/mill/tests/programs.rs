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
fn a_loop_runs_after_the_statements_of_a_used_file() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("mill-used-statements");
    std::fs::create_dir_all(&folder).expect("a folder");
    let main = folder.join("main.mill");
    std::fs::write(folder.join("used.mill"), "let a = 1\nprint(\"used {a}\")\n").expect("written");
    std::fs::write(
        &main,
        "use 'used.mill'\n\nfor n in [1, 2] {\n    print(n)\n}\nprint(\"end\")\n",
    )
    .expect("written");
    let (code, out, err) = mill(&["run", main.to_str().expect("a path")]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "used 1\n1\n2\nend\n");
}

#[test]
fn only_a_text_or_a_list_has_a_length() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("mill-len");
    std::fs::create_dir_all(&folder).expect("a folder");
    let file = folder.join("len.mill");
    let check = |text: &str| {
        std::fs::write(&file, text).expect("written");
        mill(&["check", file.to_str().expect("a path")])
    };
    let (code, _, err) = check("print(len([1, 2]) + len(\"ab\") + len([]))\n");
    assert_eq!(code, 0, "{err}");
    let (code, _, err) = check("print(len(5))\n");
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("error[MILL001]: `len` takes a text or a list, found Int\n"),
        "{err}"
    );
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
