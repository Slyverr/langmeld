//! `langmeld package web`: the files it writes for a new language.

mod support;

use std::fs;
use std::path::Path;

use support::{folder, langmeld};

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|problem| panic!("{}: {problem}", path.display()))
}

#[test]
fn a_new_language_gets_a_web_package_and_keeps_its_changes() {
    let root = folder("package-web");
    let ran = langmeld(&root, &["init", "tiny-lang"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    let ran = langmeld(&root, &["package", "web", "tiny-lang"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    let web = root.join("tiny-lang/web");
    let lib = read(&web.join("src/lib.rs"));
    assert!(lib.contains("use tiny_lang::syntax;"), "{lib}");
    assert!(lib.contains("tiny_lang::interp::run("), "{lib}");
    assert!(!lib.contains("{{"), "{lib}");
    assert!(read(&web.join("Cargo.toml")).contains("tiny-lang = { path = \"..\""));
    assert!(read(&web.join("www/config.js")).contains("\"extension\": \"tiny\""));

    fs::write(web.join("src/lib.rs"), "// mine\n").expect("written");
    let ran = langmeld(&root, &["package", "web", "tiny-lang"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(read(&web.join("src/lib.rs")), "// mine\n");
}

#[test]
fn a_folder_without_a_package_gets_no_web_package() {
    let root = folder("package-web-bare");
    fs::write(
        root.join("a.langmeld"),
        "langmeld 1\nlanguage A {}\ntokens { word = preset ident(ascii) }\nrule File = \"a\"\n",
    )
    .expect("written");
    let ran = langmeld(&root, &["package", "web", "a.langmeld"]);
    assert_eq!(ran.code, 2, "{}", ran.err);
    assert!(!root.join("web").exists());
}

#[test]
fn the_calc_playground_is_the_template() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["index.html", "main.js", "worker.js"] {
        assert_eq!(
            read(&here.join("templates/web/www").join(name)),
            read(&here.join("../../examples/web/www").join(name)),
            "{name}"
        );
    }
}

#[test]
fn the_web_package_takes_langmeld_from_where_its_library_does() {
    let root = folder("package-web-source");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = []\n\n[workspace.dependencies]\n\
         langmeld = { path = \"vendor/langmeld\" }\n",
    )
    .expect("written");
    let ran = langmeld(&root, &["init", "--lib", "crates/tiny-lang"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    let ran = langmeld(&root, &["package", "web", "crates/tiny-lang"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    let manifest = read(&root.join("crates/tiny-lang/web/Cargo.toml"));
    assert!(
        manifest.contains("langmeld = { path = \"../../../vendor/langmeld\","),
        "{manifest}"
    );
}
