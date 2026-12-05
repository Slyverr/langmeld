//! Finding the root file of a language project.

use std::path::{Path, PathBuf};

use langmeld_meta::{MANIFEST_NAME, Manifest};
use langmeld_syntax::{FileId, SourceFile};

/// A language project on the disk.
pub(crate) struct Project {
    /// The folder of the project: where `langmeld.toml` is, or the root file's folder.
    pub(crate) dir: PathBuf,
    /// The root `.langmeld` file.
    pub(crate) root: PathBuf,
}

/// Why a path cannot be used: text for the user.
pub(crate) struct Refused(pub(crate) String);

impl Refused {
    /// The reason as a failure of a command that reports its own `error:` line.
    pub(crate) fn failure(self) -> langmeld_cli::Failure {
        let text = self.0.trim_end();
        langmeld_cli::Failure::Unable(text.strip_prefix("error: ").unwrap_or(text).to_owned())
    }
}

/// The project that `path` names: a `.langmeld` file, or a folder with a manifest.
pub(crate) fn find(path: &Path) -> Result<Project, Refused> {
    if path.is_file() {
        if let Some(dir) = folder_of_root(path) {
            return Ok(Project {
                dir,
                root: path.to_path_buf(),
            });
        }
        let dir = path
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        return Ok(Project {
            dir,
            root: path.to_path_buf(),
        });
    }
    if !path.is_dir() {
        return Err(Refused(format!(
            "error: `{}` is not a file or a folder",
            path.display()
        )));
    }
    // `.`, which is what no path means, is also anywhere inside a project.
    if path == Path::new(".")
        && !path.join(MANIFEST_NAME).is_file()
        && !path.join(Manifest::default().root).is_file()
        && let Some(above) = folder_above()
    {
        return find(&above);
    }
    let manifest_path = path.join(MANIFEST_NAME);
    let manifest = if manifest_path.is_file() {
        let text = std::fs::read_to_string(&manifest_path).map_err(|error| {
            Refused(format!(
                "error: cannot read `{}`: {error}",
                manifest_path.display()
            ))
        })?;
        let name = manifest_path.to_string_lossy().replace('\\', "/");
        let file = SourceFile::new(FileId::new(0), name, text)
            .map_err(|error| Refused(format!("error: {error}")))?;
        Manifest::parse(&file).map_err(|problems| {
            Refused(langmeld_meta::render_styled(
                std::slice::from_ref(&file),
                &problems,
            ))
        })?
    } else {
        Manifest::default()
    };
    Ok(Project {
        dir: path.to_path_buf(),
        root: path.join(manifest.root),
    })
}

/// The nearest folder above the current one with a manifest, written as `..` and so on.
fn folder_above() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    let up = here
        .ancestors()
        .skip(1)
        .position(|folder| folder.join(MANIFEST_NAME).is_file())?;
    Some(std::iter::repeat_n("..", up + 1).collect())
}

/// The folder of the project whose root file is `file`: the nearest one above it with a
/// manifest, if that manifest names it.
fn folder_of_root(file: &Path) -> Option<PathBuf> {
    let folder = file
        .ancestors()
        .skip(1)
        .map(|folder| {
            if folder.as_os_str().is_empty() {
                Path::new(".")
            } else {
                folder
            }
        })
        .find(|folder| folder.join(MANIFEST_NAME).is_file())?;
    let found = find(folder).ok()?;
    let same = found.root.canonicalize().ok()? == file.canonicalize().ok()?;
    same.then_some(found.dir)
}

/// A path as it is shown: with `/`, and without a leading `./`.
pub(crate) fn shown(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix("./").map_or(text.clone(), str::to_owned)
}
