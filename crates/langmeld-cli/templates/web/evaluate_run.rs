/// Runs the program with the interpreter of the language.
fn evaluate(source: &SourceFile, parsed: &Parse, result: &mut Output) {
    use langmeld::ast::AstNode;

    let Some(program) = syntax::File::cast(parsed.syntax()) else {
        return;
    };
    let mut show = |line: &str| {
        result.output.push_str(line);
        result.output.push('\n');
    };
    if let Err(found) = {{crate}}::interp::run(&program, source.id(), &mut show) {
        let found = problem(source, &found);
        result.error = format!("{}: {}", found.code, found.message);
        (result.start, result.end) = (found.start, found.end);
    }
}
