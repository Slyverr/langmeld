//! Where the parts of a language's own representation came from, so that its
//! problems and what it does while running can point at the source.

use std::ops::{Deref, DerefMut};

use langmeld_syntax::ast::AstNode;
use langmeld_syntax::{Diagnostic, FileId, SourceFile, TextRange, TextSize};
use serde::ser::{Serialize, SerializeStruct, Serializer};

/// A place in the source.
///
/// It is written as `{"file": 0, "start": 4, "end": 9}`, counting bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Origin {
    /// The file.
    pub file: FileId,
    /// Where in it.
    pub range: TextRange,
}

impl Origin {
    /// The place `range` of `file`.
    pub fn new(file: FileId, range: TextRange) -> Self {
        Self { file, range }
    }

    /// The place of a node of `file`.
    pub fn of(file: FileId, node: &impl AstNode) -> Self {
        Self::new(file, node.range())
    }

    /// An error about this place.
    pub fn error(self, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic::error(code, self.file, self.range, message)
    }

    /// The start and end counted in UTF-16 units from the start of `file`, as web
    /// pages index their text. A place past the end of the text is its end.
    pub fn utf16(self, file: &SourceFile) -> (u32, u32) {
        let units = |offset: TextSize| {
            let text = file.text();
            let mut at = usize::from(offset).min(text.len());
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            let before = text.get(..at).unwrap_or_default();
            u32::try_from(before.encode_utf16().count()).unwrap_or(u32::MAX)
        };
        (units(self.range.start()), units(self.range.end()))
    }
}

impl Serialize for Origin {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut written = serializer.serialize_struct("Origin", 3)?;
        written.serialize_field("file", &self.file.index())?;
        written.serialize_field("start", &u32::from(self.range.start()))?;
        written.serialize_field("end", &u32::from(self.range.end()))?;
        written.end()
    }
}

/// A value and where it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub struct Located<T> {
    /// Where it was written.
    pub origin: Origin,
    /// The value.
    pub value: T,
}

impl<T> Located<T> {
    /// `value`, written at `origin`.
    pub fn new(origin: Origin, value: T) -> Self {
        Self { origin, value }
    }

    /// Another value from the same place.
    pub fn map<U>(self, change: impl FnOnce(T) -> U) -> Located<U> {
        Located::new(self.origin, change(self.value))
    }
}

impl<T> Deref for Located<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Located<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}
