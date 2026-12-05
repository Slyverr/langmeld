//! The records and functions of every file of a program.

use langmeld::FileId;
use langmeld::bind::Project;
use langmeld::kit::source_map::Origin;

use crate::load;
use crate::syntax::{FnDecl, Item, RecordDecl, TypeRef};
use crate::types::{Declarations, Record, Signature, Type};

use super::text;

pub(super) fn collect(project: &Project<'_>, files: &[FileId]) -> Declarations {
    let mut declared = Declarations::default();
    for &id in files {
        let Some(tree) = load::tree(project, id) else {
            continue;
        };
        for item in tree.items() {
            match item {
                Item::RecordDecl(decl) => record(&mut declared, id, &decl),
                Item::FnDecl(decl) => function(&mut declared, &decl),
                _ => {}
            }
        }
    }
    declared
}

fn record(declared: &mut Declarations, file: FileId, decl: &RecordDecl) {
    let Some(name) = decl.name() else {
        return;
    };
    let fields = decl
        .fields()
        .filter_map(|field| Some((text(&field.name()?), resolve(field.r#type()))))
        .collect();
    let origin = Origin::of(file, decl);
    declared
        .records
        .insert(text(&name), Record { fields, origin });
}

fn function(declared: &mut Declarations, decl: &FnDecl) {
    let Some(name) = decl.name() else {
        return;
    };
    declared.functions.insert(text(&name), signature(decl));
}

/// The signature a function declares.
pub(super) fn signature(decl: &FnDecl) -> Signature {
    let params = decl
        .params()
        .filter_map(|param| Some((text(&param.name()?), resolve(param.r#type()))))
        .collect();
    let result = decl
        .result()
        .map_or(Type::Nothing, |result| resolve(result.r#type()));
    Signature { params, result }
}

/// The type a written type means.
pub(super) fn resolve(written: Option<TypeRef>) -> Type {
    match written {
        Some(TypeRef::ListType(list)) => Type::List(Box::new(resolve(list.element()))),
        Some(TypeRef::NamedType(named)) => match text(&named).as_str() {
            "Int" => Type::Int,
            "Text" => Type::Text,
            "Bool" => Type::Bool,
            name => Type::Record(name.to_owned()),
        },
        None => Type::Unknown,
    }
}
