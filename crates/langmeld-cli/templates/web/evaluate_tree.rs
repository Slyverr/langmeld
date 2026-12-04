/// Shows the tree of the program. Change this to give what the language gives.
fn evaluate(_source: &SourceFile, parsed: &Parse, result: &mut Output) {
    result.output = format!("{:#?}", parsed.syntax());
}
