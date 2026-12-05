//! Mill, a small statically typed language with records, functions and files, built to
//! find out what Langmeld is like for a language of some size.
//!
//! A program goes through these steps, each in a module of its own:
//!
//! 1. `language/main.langmeld` parses it into the types of [`syntax`].
//! 2. [`load`] reads the files it uses.
//! 3. [`check`] gives everything a type, and reports what does not fit.
//! 4. [`ir`] lowers it to instructions, each knowing where it was written.
//! 5. [`vm`] runs the instructions.

pub mod check;
pub mod cli;
pub mod ir;
pub mod load;
pub mod types;
pub mod vm;

/// The types of the syntax trees, and the language itself.
pub mod syntax {
    langmeld::include_syntax!();
}
