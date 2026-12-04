//! The schema worked out from a grammar: what each field is, and where a tree has it.
#![cfg(not(target_arch = "wasm32"))]

use std::fmt::Write as _;

use langmeld_syntax::pattern::*;
use langmeld_syntax::{
    Assoc, ExprSpec, FileId, IdentStyle, Language, LanguageBuilder, Preset, Schema, SourceFile,
    Token, choice, seq,
};

fn base() -> LanguageBuilder {
    Language::builder("places")
        .token(Token::skip("ws", r"[ \t\r\n]+"))
        .token(Token::preset("ident", Preset::Ident(IdentStyle::Xid)))
}

/// Every union and node, with the place of each field.
fn describe(schema: &Schema) -> String {
    let mut out = String::new();
    for (name, members) in schema.unions() {
        writeln!(out, "union {name} = {}", members.join(" | ")).unwrap();
    }
    for node in schema.nodes() {
        writeln!(out, "{}", node.name).unwrap();
        for field in &node.fields {
            let kinds: Vec<_> = field.nodes.iter().chain(&field.tokens).cloned().collect();
            let place = match &field.place {
                None => "nowhere".to_owned(),
                Some(place) => format!(
                    "after {} skip {} before {}",
                    place.after.as_deref().unwrap_or("-"),
                    place.skip,
                    place.before.as_deref().unwrap_or("-"),
                ),
            };
            writeln!(
                out,
                "  {}: {} {:?}, {place}",
                field.name,
                kinds.join(" | "),
                field.cardinality
            )
            .unwrap();
        }
    }
    out
}

fn name() -> Pattern {
    r("Name")
}

#[test]
fn fields_are_found_by_what_surrounds_them() {
    let a = |label: &str| field(label, name());
    let language = base()
        .rule(
            "File",
            many(choice![
                r("Pair"),
                r("Either"),
                r("Cut"),
                r("Again"),
                r("Split"),
                r("Twice"),
                r("Either2"),
                r("Listed"),
                r("Look"),
                r("Words"),
                r("Value")
            ]),
        )
        .rule("Name", r("ident"))
        .rule("Pair", seq![lit("pair"), a("left"), a("right")])
        .rule(
            "Either",
            seq![
                lit("either"),
                choice![seq![lit("a"), a("x")], seq![lit("b"), a("y")]],
                a("z")
            ],
        )
        .rule(
            "Cut",
            seq![lit("cut"), opt(a("first")), lit(";"), a("second")],
        )
        .rule(
            "Again",
            seq![lit("again"), lit(";"), a("one"), lit(";"), a("two")],
        )
        .rule(
            "Twice",
            seq![
                lit("twice"),
                choice![seq![lit("a"), a("v")], seq![lit("b"), a("v")]]
            ],
        )
        .rule(
            "Either2",
            seq![
                lit("other"),
                choice![
                    seq![lit("c"), a("v")],
                    seq![lit("d"), name(), lit(":"), a("v")]
                ]
            ],
        )
        .rule("Split", seq![lit("split"), a("v"), lit("to"), a("v")])
        .rule(
            "Listed",
            seq![
                lit("list"),
                field("items", sep(name(), ",")),
                lit("end"),
                a("tail")
            ],
        )
        .rule(
            "Look",
            seq![
                lit("look"),
                not(lit("!")),
                field("word", choice![lit("yes"), lit("no")]),
                attempt(a("last"))
            ],
        )
        .rule(
            "Words",
            seq![lit("words"), many(field("w", name())), terminated(lit(";"))],
        )
        .expr(
            ExprSpec::new("Value")
                .atom("Var", field("name", r("ident")))
                .prefix("Neg", ["-"], 9)
                .infix("Add", ["+"], 5, Assoc::Left)
                .postfix(
                    "Index",
                    seq![lit("["), field("at", r("Value")), lit("]")],
                    10,
                )
                .postfix(
                    "Call",
                    seq![lit("("), field("operand", r("Name")), lit(")")],
                    10,
                ),
        )
        .build();
    let language = match language {
        Ok(language) => language,
        Err(problems) => panic!(
            "{:?}",
            problems.iter().map(|p| &p.message).collect::<Vec<_>>()
        ),
    };
    insta::assert_snapshot!(describe(language.schema()));

    // A field written in two alternatives is found in both.
    for (text, expected) in [("twice a x", "x"), ("twice b y", "y")] {
        let file = SourceFile::new(FileId::new(0), "test", text).expect("small");
        let tree = langmeld_syntax::parse(&language, &file).syntax();
        let node = tree.first_child().expect("one node");
        let found: Vec<_> = language
            .field(&node, "v")
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(found, [expected], "{text}");
    }
}
