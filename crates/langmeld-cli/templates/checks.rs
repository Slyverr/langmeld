//! What {{Name}} checks beyond its grammar. The `check` command and the language server
//! show it, for files that parse without problems.

use langmeld::ast::AstNode;
use langmeld::{Diagnostic, Parse, SourceFile};

use crate::syntax::{Expr, Product};

/// What `explain` says about each code of these checks.
pub const EXPLANATIONS: [(&str, &str); 1] = [(
    "{{CODE}}004",
    "A number is divided by a literal zero, so running the division can only fail.",
)];

/// Warns about divisions by a literal zero, found without running the program.
pub fn divisions_by_zero(file: &SourceFile, parsed: &Parse) -> Vec<Diagnostic> {
    parsed
        .syntax()
        .descendants()
        // The nodes of one kind, as the type the grammar gives them.
        .filter_map(Product::cast)
        .filter(|product| product.operator().is_some_and(|operator| operator.text() == "/"))
        .filter(|product| {
            matches!(product.rhs(), Some(Expr::Number(zero))
                if zero.syntax().text().to_string().trim() == "0")
        })
        .map(|product| {
            Diagnostic::warning(
                "{{CODE}}004",
                file.id(),
                product.range(),
                "this divides by zero",
            )
        })
        .collect()
}
