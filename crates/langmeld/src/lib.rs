//! Langmeld is an experimental Rust framework for building languages.
//!
//! **Experimental:** the API may change in any minor release.
//!
//! This facade is the only crate users depend on. A language is declared in a `.langmeld`
//! file, read with [`load_language`], and run with [`parse`]:
//!
//! ```
//! use langmeld::{FileId, Source, SourceFile, load_language, parse};
//!
//! let loaded = load_language(Source::text(
//!     "greeting.langmeld",
//!     r#"langmeld 1
//! language Greeting { extensions "hi" }
//! tokens { skip space = /[ \t\n]+/
//!          name = preset ident(ascii) }
//! rule File = Greeting*
//! rule Greeting = "hello" who:name
//! "#,
//! ))?;
//! let file = SourceFile::new(FileId::new(0), "a.hi", "hello world hello rust")?;
//! let parsed = parse(&loaded.language, &file);
//! assert!(parsed.diagnostics.is_empty());
//! assert_eq!(parsed.syntax().children().count(), 2);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The same language can be declared in Rust with [`Language::builder`], or compiled when
//! the program is built with [`build::embed`] and read with [`Source::embedded`].
//! Everything the syntax crate offers is also at [`syntax`].
//!
//! A build script can also write Rust types for the trees of the language, with
//! [`build::generate`], and a program includes them with [`include_syntax!`]. The
//! optional features add a command line for the language (`cli`) and help with what a
//! language does with its trees (`kit`).

pub use langmeld_meta::codegen;
pub use langmeld_meta::{
    BindRules, Binding, Bins, Editor, EditorRule, Layout, LoadError, Loaded, MANIFEST_NAME,
    Manifest, Package, Project, Source, VsCode, build, load_language,
};
pub use langmeld_syntax as syntax;
pub use langmeld_syntax::{
    Assoc, Cardinality, CompletedMarker, Diagnostic, Diagnostics, EmbedError, ExprSpec, ExternRule,
    Externals, FieldSchema, FileId, Fix, FloatPreset, GreenNode, IdentStyle, IntPreset,
    Interpolation, Label, Language, LanguageBuilder, LexCursor, LexLimits, Lexed, Lexeme, Lexer,
    LexerBuilder, LineCol, LineIndex, Lookahead, Marker, NodeSchema, Parse, ParseLimits, Parser,
    Pattern, Preset, Schema, SchemaError, Severity, SourceFile, StringParts, StringPreset,
    SyntaxElement, SyntaxKind, SyntaxLanguage, SyntaxNode, SyntaxToken, Terminators, TextEdit,
    TextRange, TextSize, TextTooLarge, Token, TokenClass, TokenSpec, TreeBuilder, Utf16LineCol,
    ast, closest, codes, explain, parse, pattern,
};

/// The command line of a language: the standard commands and your own, on `clap`, which
/// it re-exports.
#[cfg(feature = "cli")]
pub mod cli {
    pub use langmeld_cli::clap;
    pub use langmeld_cli::{
        App, Failure, Format, check_files, check_files_with, error_line, files_in, line,
        parse_file, read, report, run_corpus,
    };
}

/// Names across the files of a project: what each name means, the names nothing defines,
/// and renaming safely. A language declares how names bind in the `bind` block of its
/// grammar. See the guide on names and projects.
#[cfg(feature = "bind")]
pub mod bind {
    pub use langmeld_ide::bind::{
        Bindings, DEFAULT_FILE_LIMIT, DEFAULT_FILES_LIMIT, Definition, Member, MemberAccess,
        Project, ProjectFile, Reference, RenameError, Resolver,
    };
}

/// Where the files of a project come from, and the project file of a language's users,
/// such as `mylang.toml`, read into a type the language chooses.
#[cfg(feature = "bind")]
pub mod project {
    pub use langmeld_ide::project::{
        DiskFiles, FileProvider, ManifestError, MemoryFiles, Overlay, ProjectManifest, find_up,
        keys,
    };
}

/// The language server of a language: errors, colours, outline, folding, selection ranges
/// and keyword completion in editors that speak the Language Server Protocol, from the
/// grammar alone. See the guide on editor support.
#[cfg(feature = "lsp")]
pub mod ide {
    pub use langmeld_ide::{
        DEFAULT_LIMIT, LanguageHooks, Message, ProjectFileKind, Served, Server, StdioTransport,
        Transport, serve, serve_with,
    };
}

/// Help with what a language does with its trees.
#[cfg(feature = "kit")]
pub mod kit {
    pub use langmeld_ide::kit::{interp, literal, lower, source_map};
}

/// Includes the types that [`build::generate`] wrote, inside a module:
///
/// ```ignore
/// pub mod syntax {
///     langmeld::include_syntax!();
/// }
/// ```
#[macro_export]
macro_rules! include_syntax {
    () => {
        include!(concat!(env!("OUT_DIR"), "/syntax.rs"));
    };
}

/// The guide's code blocks, compiled and run as doc tests so they stay correct.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guides/write-a-langmeld-file.md")]
struct WriteALangmeldFileGuide;

/// The guide's code blocks, compiled and run as doc tests so they stay correct.
#[cfg(all(doctest, feature = "bind"))]
#[doc = include_str!("../../../docs/guides/names-and-projects.md")]
struct NamesAndProjectsGuide;

/// The guide's code blocks, compiled and run as doc tests so they stay correct.
#[cfg(all(doctest, feature = "lsp"))]
#[doc = include_str!("../../../docs/guides/editor-support.md")]
struct EditorSupportGuide;
