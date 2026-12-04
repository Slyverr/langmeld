//! Answers for programs as a native build gives them, which `test.mjs` compares with
//! the answers of the WebAssembly build. Reads a JSON list of programs from standard
//! input and writes a JSON list of answers.

use calc_web::{check, compile};
use serde_json::{Value, json};

fn main() -> Result<(), serde_json::Error> {
    let programs: Vec<String> = serde_json::from_reader(std::io::stdin())?;
    let answers: Vec<Value> = programs
        .iter()
        .map(|program| {
            let problems: Vec<Value> = check(program)
                .into_iter()
                .map(|p| {
                    json!({ "code": p.code, "message": p.message, "warning": p.warning,
                            "start": p.start, "end": p.end })
                })
                .collect();
            let ran = compile(program);
            json!({ "problems": problems, "output": ran.output, "error": ran.error,
                    "start": ran.start, "end": ran.end })
        })
        .collect();
    println!("{}", Value::from(answers));
    Ok(())
}
