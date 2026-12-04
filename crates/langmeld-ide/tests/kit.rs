//! Origins, lowering a tree into a language's own types, and reading literals.

use core::time::Duration;

use calc::syntax::{self, Expr, File, Item};
use langmeld_ide::kit::literal::{self, LiteralError};
use langmeld_ide::kit::lower::Lower;
use langmeld_ide::kit::source_map::{Located, Origin};
use langmeld_syntax::ast::AstNode;
use langmeld_syntax::{FileId, SourceFile, TextRange, TextSize};

fn range(start: u32, end: u32) -> TextRange {
    TextRange::new(TextSize::new(start), TextSize::new(end))
}

#[test]
fn whole_numbers() {
    assert_eq!(literal::int::<i64>("42"), Ok(42));
    assert_eq!(literal::int::<i64>("0xff_ff"), Ok(0xffff));
    assert_eq!(literal::int::<u8>("0b1010"), Ok(10));
    assert_eq!(literal::int::<u32>("0o17"), Ok(15));
    assert_eq!(literal::int::<i64>("1_000_000"), Ok(1_000_000));
    let problem = literal::int::<u8>("300").expect_err("too large");
    assert_eq!(problem.range, range(0, 3));
    assert!(problem.message.contains("too large"));
    assert!(literal::int::<u128>(&"9".repeat(60)).is_err());
    for wrong in ["", "x", "0x", "1a", "0b2", "-1", "+1", "_"] {
        assert!(literal::int::<i64>(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn fractions() {
    assert_eq!(literal::float("1.5e-3"), Ok(0.0015));
    assert_eq!(literal::float("1_000.5"), Ok(1000.5));
    assert_eq!(literal::float("2"), Ok(2.0));
    assert!(literal::float("1e999").is_err());
    for wrong in ["", "inf", "nan", "-1.0", "1..2", "e5"] {
        assert!(literal::float(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn texts() {
    let read = |text| literal::string(text);
    assert_eq!(read(r#""a\n\t\"b\\""#).as_deref(), Ok("a\n\t\"b\\"));
    assert_eq!(read(r"'it\'s'").as_deref(), Ok("it's"));
    assert_eq!(read(r#""\x41\u{1F600}\0""#).as_deref(), Ok("A😀\0"));
    let problem = |text| read(text).expect_err("wrong");
    // The range is that of the escape, within the literal.
    assert_eq!(problem(r#""ab\q""#).range, range(3, 5));
    assert_eq!(problem(r#""\u{110000}""#).range, range(1, 11));
    assert_eq!(problem(r#""é\x80""#).range, range(3, 7));
    for wrong in [
        r#""open"#,
        "bare",
        "",
        "\"",
        r#""\u{}""#,
        r#""\u41""#,
        r#""\x4""#,
        "\"\\",
    ] {
        assert!(read(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn durations() {
    assert_eq!(literal::duration("700ms"), Ok(Duration::from_millis(700)));
    assert_eq!(literal::duration("2s"), Ok(Duration::from_secs(2)));
    assert_eq!(literal::duration("1.5m"), Ok(Duration::from_secs(90)));
    assert_eq!(literal::duration("3h"), Ok(Duration::from_secs(10_800)));
    assert_eq!(literal::duration("5us"), Ok(Duration::from_micros(5)));
    assert_eq!(literal::duration("5µs"), Ok(Duration::from_micros(5)));
    assert_eq!(literal::duration("8ns"), Ok(Duration::from_nanos(8)));
    assert_eq!(
        literal::duration("2d").expect_err("unit").range,
        range(1, 2)
    );
    for wrong in ["", "s", "10", "1e400s", "-1s", "99999999999999999999h"] {
        assert!(literal::duration(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn a_literal_problem_points_into_the_source() {
    let problem = LiteralError {
        range: range(1, 3),
        message: "wrong".to_owned(),
    };
    let found = problem.diagnostic(Origin::new(FileId::new(2), range(10, 20)));
    assert_eq!(found.code, "LM-K002");
    assert_eq!((found.file, found.range), (FileId::new(2), range(11, 13)));
}

/// What a `let` of Calc means here.
#[derive(Debug, serde::Serialize)]
struct Binding {
    name: String,
    value: Located<i64>,
}

/// The code, offset and message of each problem.
type Problems = Vec<(&'static str, u32, String)>;

fn lower(text: &str) -> Result<Vec<Located<Binding>>, Problems> {
    let file = SourceFile::new(FileId::new(0), "a.calc", text).expect("small");
    let parsed = langmeld_syntax::parse(syntax::language(), &file);
    let tree = File::cast(parsed.syntax()).expect("a file");
    let mut lower = Lower::new(file.id());
    let lets = tree.items().filter_map(|item| match item {
        Item::LetStmt(it) => Some(it),
        _ => None,
    });
    let found = lower.each(lets, |lower, statement| {
        let name = lower.part(statement.name(), &statement, "name")?;
        let value = lower.part(statement.value(), &statement, "value")?;
        let Expr::Literal(literal) = value else {
            lower.error(lower.origin(&value), "DEMO01", "only numbers can be bound");
            return None;
        };
        let value = lower.literal(&literal, literal::int::<i64>)?;
        Some(Binding {
            name: name.syntax().text().to_string(),
            value,
        })
    });
    lower.finish(found).map_err(|found| {
        found
            .iter()
            .map(|d| (d.code, d.range.start().into(), d.message.clone()))
            .collect()
    })
}

#[test]
fn lowering_keeps_origins() {
    let found = lower("let a = 1;\nlet b = 0x10;\n").expect("good");
    assert_eq!(found.len(), 2);
    assert_eq!(found[1].name, "b");
    assert_eq!(found[1].value.value.value, 16);
    assert_eq!(u32::from(found[1].value.value.origin.range.start()), 19);
    let written = serde_json::to_value(found[0].value.value).expect("serializes");
    assert_eq!(
        written,
        serde_json::json!({ "origin": { "file": 0, "start": 8, "end": 9 }, "value": 1 })
    );
}

#[test]
fn lowering_collects_every_problem() {
    let found = lower("let a = b;\nlet c = 99999999999999999999;\nlet = 1;\n");
    let found = found.expect_err("three problems");
    let codes: Vec<_> = found.iter().map(|found| found.0).collect();
    assert_eq!(codes, ["DEMO01", "LM-K002", "LM-K001"]);
    assert!(found[2].2.contains("name"), "{found:?}");
}

#[test]
fn origins_count_as_editors_do() {
    let file = SourceFile::new(FileId::new(0), "a", "é😀 x\ny").expect("small");
    let origin = Origin::new(file.id(), range(7, 10));
    assert_eq!(origin.utf16(&file), (4, 7));
    // Past the end is the end.
    assert_eq!(Origin::new(file.id(), range(7, 99)).utf16(&file), (4, 7));
}
