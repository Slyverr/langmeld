//! Reading a program and the files it uses.

use langmeld::ast::AstNode;
use langmeld::bind::Project;
use langmeld::project::DiskFiles;
use langmeld::{Diagnostic, FileId, SourceFile};

use crate::syntax::{File, Item, Use, loaded};

/// A project that holds the file called `name` with the text `text`, and every file it
/// uses. `None` if the text is too large.
pub fn project(name: &str, text: &str) -> Option<(Project<'static>, FileId)> {
    let mut project = Project::new(loaded());
    let id = project.set(name, text)?;
    // This reads the files it uses, and the files those use.
    project.open(name, &DiskFiles);
    // Opening read the file from the disk; the text given is the one meant, as an editor's
    // unsaved text is.
    project.set(name, text)?;
    Some((project, id))
}

/// The files that `root` uses, directly or not, and `root` itself last. Each is listed
/// once, after the files it uses, which is the order they run in.
pub fn order(project: &Project<'_>, root: FileId) -> Vec<FileId> {
    let mut done = Vec::new();
    visit(project, root, &mut Vec::new(), &mut done);
    done
}

fn visit(project: &Project<'_>, id: FileId, seen: &mut Vec<FileId>, done: &mut Vec<FileId>) {
    if seen.contains(&id) {
        return;
    }
    seen.push(id);
    for statement in uses(project, id) {
        if let Some(used) = used(project, id, &statement) {
            visit(project, used, seen, done);
        }
    }
    done.push(id);
}

/// The tree of a file of the project.
pub fn tree(project: &Project<'_>, id: FileId) -> Option<File> {
    File::cast(project.file(id)?.parse().syntax())
}

/// The `use` statements of a file.
pub fn uses(project: &Project<'_>, id: FileId) -> Vec<Use> {
    tree(project, id).map_or_else(Vec::new, |file| {
        file.items()
            .filter_map(|item| match item {
                Item::Use(statement) => Some(statement),
                _ => None,
            })
            .collect()
    })
}

/// The file a `use` names, if it could be read.
pub fn used(project: &Project<'_>, id: FileId, statement: &Use) -> Option<FileId> {
    let path = statement.file()?;
    project.import_at(id, path.range().start())
}

/// The problems of parsing every file in `files`.
pub fn parse_problems(project: &Project<'_>, files: &[FileId]) -> Vec<Diagnostic> {
    files
        .iter()
        .filter_map(|&id| project.file(id))
        .flat_map(|file| file.parse().diagnostics.iter().cloned())
        .collect()
}

/// Every source of the project, which showing problems needs.
pub fn sources(project: &Project<'_>) -> Vec<SourceFile> {
    project.files().map(|file| file.source().clone()).collect()
}
