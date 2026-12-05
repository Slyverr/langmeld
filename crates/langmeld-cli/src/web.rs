//! `langmeld package web`: a WebAssembly crate and a playground page for a language.

use std::path::Path;

use langmeld_cli::{CARE, Failure, GOOD, paint, read, status};
use langmeld_meta::{Source, load_language};
use serde_json::json;

use crate::project;

/// The `name` in the `[package]` table of a `Cargo.toml`.
fn package_name(manifest: &str) -> Option<&str> {
    let mut package = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            package = line == "[package]";
        } else if package
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "name"
        {
            return value.trim().strip_prefix('"')?.split('"').next();
        }
    }
    None
}

/// Where the web package takes Langmeld from: where the library of the language does, so
/// that both are built with one copy. `None` if the library does not say.
fn source_of(library: &Path, manifest: &str) -> Option<String> {
    let table: toml::Table = toml::from_str(manifest).ok()?;
    let mut dependency = table.get("dependencies")?.get("langmeld")?.clone();
    // From the web package to the folder that paths are written from.
    let mut up = "../".to_owned();
    if dependency.get("workspace").is_some() {
        // Without `..`, so that each ancestor is one folder higher.
        let full = library.canonicalize().ok()?;
        let (depth, shared) = full.ancestors().enumerate().find_map(|(depth, folder)| {
            let text = std::fs::read_to_string(folder.join("Cargo.toml")).ok()?;
            let table: toml::Table = toml::from_str(&text).ok()?;
            let dependencies = table.get("workspace")?.get("dependencies")?;
            Some((depth, dependencies.get("langmeld")?.clone()))
        })?;
        up = "../".repeat(depth + 1);
        dependency = shared;
    }
    let text = |key: &str| dependency.get(key).and_then(toml::Value::as_str);
    if let Some(path) = text("path") {
        let from = if Path::new(path).is_absolute() {
            ""
        } else {
            &up
        };
        return Some(format!("path = {}", json!(format!("{from}{path}"))));
    }
    if let Some(repository) = text("git") {
        let mut source = format!("git = {}", json!(repository));
        for key in ["branch", "tag", "rev"] {
            if let Some(value) = text(key) {
                source = format!("{source}, {key} = {}", json!(value));
            }
        }
        return Some(source);
    }
    let version = dependency.as_str().or_else(|| text("version"))?;
    Some(format!("version = {}", json!(version)))
}

/// Writes the web package of the language library at `path` into its `web` folder.
/// Files that are there already are kept, since they are meant to be changed.
pub(crate) fn run(path: &Path, local: Option<&str>) -> Result<(), Failure> {
    let found = project::find(path).map_err(project::Refused::failure)?;
    let loaded = load_language(Source::path(&found.root).generic()).map_err(|error| {
        langmeld_cli::error_line(
            langmeld_meta::render_styled(&error.files, &error.diagnostics).trim_end(),
        );
        Failure::Found
    })?;
    let manifest = read(&found.dir.join("Cargo.toml"))?;
    let package = package_name(&manifest).ok_or_else(|| {
        Failure::Unable(
            "the `Cargo.toml` of the project names no package; run this in a language \
             library, such as one `langmeld init` writes"
                .to_owned(),
        )
    })?;
    let language = loaded.language.name();
    let extension = loaded.language.extensions().next().unwrap_or("txt");
    let program = std::fs::read_to_string(found.dir.join(format!("examples/hello.{extension}")))
        .unwrap_or_default();
    // Projects made before 0.9 have the interpreter in one file.
    let interpreter = ["src/interp/mod.rs", "src/interp.rs"].iter().any(|path| {
        std::fs::read_to_string(found.dir.join(path))
            .is_ok_and(|text| text.contains("pub fn run(file: &File"))
    });
    let evaluate = if interpreter {
        include_str!("../templates/web/evaluate_run.rs")
    } else {
        include_str!("../templates/web/evaluate_tree.rs")
    };
    let source = match local {
        Some(path) => format!("path = {}", json!(path.replace('\\', "/"))),
        None => source_of(&found.dir, &manifest)
            .unwrap_or_else(|| format!("version = \"{}\"", env!("CARGO_PKG_VERSION"))),
    };
    let fill = |template: &str| {
        template
            .replace("{{evaluate}}", evaluate)
            .replace("{{name}}", package)
            .replace("{{crate}}", &package.replace('-', "_"))
            .replace("{{Name}}", language)
            .replace("{{extension}}", extension)
            .replace("{{source}}", &source)
    };
    let config = json!({
        "id": language.to_lowercase(),
        "name": language,
        "extension": extension,
        "program": program,
    });
    let files = [
        (
            "Cargo.toml",
            fill(include_str!("../templates/web/Cargo.toml.template")),
        ),
        ("src/lib.rs", fill(include_str!("../templates/web/lib.rs"))),
        (
            "build.sh",
            include_str!("../templates/web/build.sh").to_owned(),
        ),
        (
            "README.md",
            fill(include_str!("../templates/web/README.md")),
        ),
        (
            ".gitignore",
            include_str!("../templates/web/gitignore.template").to_owned(),
        ),
        (
            "www/index.html",
            include_str!("../templates/web/www/index.html").to_owned(),
        ),
        (
            "www/main.js",
            include_str!("../templates/web/www/main.js").to_owned(),
        ),
        (
            "www/worker.js",
            include_str!("../templates/web/www/worker.js").to_owned(),
        ),
        (
            "www/config.js",
            format!("// What the playground opens with.\nexport default {config:#};\n"),
        ),
    ];
    let out = found.dir.join("web");
    for (name, text) in files {
        let path = out.join(name);
        if path.exists() {
            status(&format!(
                "{} {}.",
                paint(CARE, "Kept"),
                project::shown(&path)
            ));
            continue;
        }
        let unable =
            |problem: std::io::Error| Failure::Unable(format!("{}: {problem}", path.display()));
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(unable)?;
        }
        std::fs::write(&path, text).map_err(unable)?;
    }
    status(&format!(
        "{1} the web package to {0}. To try it:\n\n    bash {0}/build.sh\n    \
         python3 -m http.server -d {0}/www",
        project::shown(&out),
        paint(GOOD, "Wrote")
    ));
    Ok(())
}
