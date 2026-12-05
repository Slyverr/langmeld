//! {{Name}}, a language built with Langmeld.
//!
//! The grammar is in `language/main.langmeld`; the build script turns it into the
//! types of [`syntax`]. What programs mean is in [`interp`], what is checked before they
//! run in [`checks`], and the commands in [`cli`].

pub mod checks;
pub mod cli;
pub mod interp;

/// The types of the syntax trees, and the language itself.
pub mod syntax {
    langmeld::include_syntax!();
}
