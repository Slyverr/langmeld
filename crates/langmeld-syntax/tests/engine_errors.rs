//! What the grammar engine says, and where it goes on, after text it cannot use.
#![cfg(not(target_arch = "wasm32"))]

use std::fmt::Write as _;

use langmeld_syntax::pattern::*;
use langmeld_syntax::{
    Assoc, ExprSpec, FileId, IdentStyle, IntPreset, Language, LanguageBuilder, Preset, SourceFile,
    Token, choice, parse, seq,
};

fn base() -> LanguageBuilder {
    Language::builder("errors")
        .token(Token::skip("ws", r"[ \t\r\n]+"))
        .token(Token::preset("ident", Preset::Ident(IdentStyle::Xid)))
        .token(Token::preset("int", Preset::Int(IntPreset::default())))
}

/// Each input with its problems.
fn report(builder: LanguageBuilder, inputs: &[&str]) -> String {
    let language = match builder.build() {
        Ok(language) => language,
        Err(problems) => panic!(
            "{:?}",
            problems.iter().map(|p| &p.message).collect::<Vec<_>>()
        ),
    };
    let mut out = String::new();
    for text in inputs {
        let file = SourceFile::new(FileId::new(0), "test", *text).expect("small");
        let parse = langmeld_syntax::parse(&language, &file);
        writeln!(out, "{text:?}").unwrap();
        for d in &parse.diagnostics {
            writeln!(out, "  {:?} {}", d.range, d.message).unwrap();
        }
    }
    out
}

#[test]
fn lists_and_expressions_are_named_and_recovered() {
    let grammar = base()
        .rule("File", many(choice![r("List"), r("Let"), r("Block")]))
        .rule("List", seq![lit("["), sep(r("Value"), ","), lit("]")])
        .rule("Block", seq![lit("{"), sep(r("Pair"), ","), lit("}")])
        .rule("Pair", seq![r("ident"), lit(":"), r("Value")])
        .rule(
            "Let",
            seq![lit("let"), r("ident"), lit("="), r("Value"), lit("end")],
        )
        .expr(
            ExprSpec::new("Value")
                .atom("Num", r("int"))
                .atom("Var", r("ident"))
                .infix("Add", ["+"], 5, Assoc::Left)
                .infix("Less", ["<"], 4, Assoc::None),
        )
        .describe("Value", "a value")
        .describe("Pair", "a pair");
    insta::assert_snapshot!(report(
        grammar,
        &[
            "[1, = 2]",
            "[= ]",
            "{ a: 1, 5 b: 2 }",
            "let x = = end",
            "let x = 1 + end",
            "let x = 1 < 2 < 3 end",
            "let x 5 end [1]",
            "let x = 1 en [2]",
            "[1 2] let",
        ]
    ));
}

#[test]
fn contextual_words_end_lists_and_stand_in_for_each_other() {
    let grammar = base()
        .contextual(["use", "from", "done"])
        .rule("File", many(r("Use")))
        .rule(
            "Use",
            seq![
                lit("use"),
                sep(r("Name"), ","),
                lit("from"),
                r("Name"),
                lit("done")
            ],
        )
        .rule("Name", r("ident"));
    insta::assert_snapshot!(report(
        grammar,
        &[
            "use a, b from c done",
            "use a 1 from c done",
            "use a from c\ndon use b from c done",
        ]
    ));
}

#[test]
fn a_misspelt_word_that_ends_a_list_is_one_problem() {
    let grammar = base()
        .contextual(["use", "from", "done"])
        .rule("File", many(r("Use")))
        .rule(
            "Use",
            seq![
                lit("use"),
                sep(r("Name"), ","),
                lit("from"),
                r("Name"),
                lit("done")
            ],
        )
        .rule("Name", r("ident"));
    insta::assert_snapshot!(report(
        grammar,
        &[
            "use a form c done",
            "use a, b fom c done use d from c done",
            "use a fromm c done",
            // Not like `from`, so a separator is missing.
            "use a b from c done",
            // Like `from`, but `from` follows, so it is a name.
            "use a form from c done",
        ]
    ));
}

#[test]
fn a_rule_named_in_the_plural_is_asked_for_without_an_article() {
    let grammar = base()
        .rule("File", many(r("Call")))
        .rule("Call", seq![lit("call"), r("Params"), lit("done")])
        .rule("Params", seq![r("ident"), many(seq![lit(","), r("ident")])]);
    let language = grammar.build().expect("the grammar is valid");
    let source = SourceFile::new(FileId::new(0), "x", "call a b done").expect("small");
    let found = parse(&language, &source).diagnostics;
    assert_eq!(found[0].message, "expected params, found `b`");
}
