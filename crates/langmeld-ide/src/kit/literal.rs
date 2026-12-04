//! Reading the values that literals write: numbers, texts and durations. A problem
//! says which part of the literal is wrong.
//!
//! ```
//! use core::time::Duration;
//! use langmeld_ide::kit::literal;
//!
//! assert_eq!(literal::int::<i64>("0xff_ff"), Ok(65_535));
//! assert_eq!(literal::string(r#""a\n""#).as_deref(), Ok("a\n"));
//! assert_eq!(literal::duration("700ms"), Ok(Duration::from_millis(700)));
//! assert!(literal::int::<u8>("256").is_err());
//! ```

use std::error::Error;
use std::fmt;
use std::str::CharIndices;

use core::time::Duration;
use langmeld_syntax::{Diagnostic, TextRange, TextSize};

use super::source_map::Origin;

/// Why a literal cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiteralError {
    /// The part that is wrong, counted from the start of the literal.
    pub range: TextRange,
    /// What is wrong with it.
    pub message: String,
}

impl LiteralError {
    /// The problem as an error in the source, for a literal written at `literal`.
    pub fn diagnostic(&self, literal: Origin) -> Diagnostic {
        let start = literal.range.start();
        let inside = |offset: TextSize| {
            start
                .checked_add(offset)
                .unwrap_or(start)
                .min(literal.range.end())
        };
        let range = TextRange::new(inside(self.range.start()), inside(self.range.end()));
        Diagnostic::error("LM-K002", literal.file, range, self.message.clone())
    }
}

impl fmt::Display for LiteralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for LiteralError {}

/// A problem with the bytes `from..to` of a literal.
fn problem(from: usize, to: usize, message: impl Into<String>) -> LiteralError {
    let size = |at: usize| TextSize::try_from(at).unwrap_or_default();
    LiteralError {
        range: TextRange::new(size(from), size(to.max(from))),
        message: message.into(),
    }
}

fn whole(text: &str, message: impl Into<String>) -> LiteralError {
    problem(0, text.len(), message)
}

/// A whole number: decimal, or after `0x`, `0o` or `0b`, with `_` between digits.
/// It has no sign; a minus is an operator of the language.
pub fn int<T: TryFrom<u128>>(text: &str) -> Result<T, LiteralError> {
    let (radix, digits) = match text.get(..2) {
        Some("0x" | "0X") => (16, 2),
        Some("0o" | "0O") => (8, 2),
        Some("0b" | "0B") => (2, 2),
        _ => (10, 0),
    };
    let too_large = || whole(text, "the number is too large");
    let mut value: u128 = 0;
    let mut any = false;
    for (at, c) in text.char_indices().skip(digits) {
        if c == '_' {
            continue;
        }
        let digit = c
            .to_digit(radix)
            .ok_or_else(|| problem(at, at + c.len_utf8(), format!("`{c}` is not a digit here")))?;
        value = value
            .checked_mul(u128::from(radix))
            .and_then(|value| value.checked_add(u128::from(digit)))
            .ok_or_else(too_large)?;
        any = true;
    }
    if !any {
        return Err(whole(text, "a number is expected"));
    }
    T::try_from(value).map_err(|_| too_large())
}

/// A number that may have a fraction and an exponent, as `1.5e-3`, with `_` between
/// digits. It has no sign.
pub fn float(text: &str) -> Result<f64, LiteralError> {
    let digits: String = text.chars().filter(|&c| c != '_').collect();
    // Rust also reads signs and words such as `inf`.
    let starts = digits.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    let value: f64 = starts
        .then(|| digits.parse().ok())
        .flatten()
        .ok_or_else(|| whole(text, "a number is expected"))?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(whole(text, "the number is too large"))
    }
}

/// The character that the escape after the `\` at `start` writes.
fn escape(text: &str, start: usize, rest: &mut CharIndices<'_>) -> Result<char, LiteralError> {
    let end_of = |rest: &CharIndices<'_>| text.len() - rest.as_str().len();
    let Some((_, kind)) = rest.next() else {
        return Err(problem(start, text.len(), "this escape is incomplete"));
    };
    let wrong = |rest: &CharIndices<'_>, message: &str| problem(start, end_of(rest), message);
    match kind {
        'n' => Ok('\n'),
        't' => Ok('\t'),
        'r' => Ok('\r'),
        '0' => Ok('\0'),
        '\\' | '"' | '\'' => Ok(kind),
        'x' => {
            let mut value = 0;
            for _ in 0..2 {
                let digit = rest.next().and_then(|(_, c)| c.to_digit(16));
                let digit = digit.ok_or_else(|| wrong(rest, "`\\x` takes two hex digits"))?;
                value = value * 16 + digit;
            }
            char::from_u32(value)
                .filter(char::is_ascii)
                .ok_or_else(|| wrong(rest, "`\\x` writes up to 7f; use `\\u{…}` for more"))
        }
        'u' => {
            let form = "write `\\u{…}` with one to six hex digits";
            if rest.next().map(|(_, c)| c) != Some('{') {
                return Err(wrong(rest, form));
            }
            let (mut value, mut digits) = (0u32, 0);
            loop {
                match rest.next().map(|(_, c)| c) {
                    Some('}') if digits > 0 => break,
                    Some(c) if digits < 6 && c.is_ascii_hexdigit() => {
                        value = value * 16 + c.to_digit(16).unwrap_or(0);
                        digits += 1;
                    }
                    _ => return Err(wrong(rest, form)),
                }
            }
            char::from_u32(value).ok_or_else(|| wrong(rest, "there is no such character"))
        }
        other => Err(wrong(rest, &format!("`\\{other}` is not an escape"))),
    }
}

/// The text that a string in `"` or `'` writes, with the escapes `\n`, `\t`, `\r`,
/// `\0`, `\\`, `\"`, `\'`, `\x41` and `\u{1F600}`.
pub fn string(text: &str) -> Result<String, LiteralError> {
    let quote = text.chars().next().filter(|&c| c == '"' || c == '\'');
    let quote = quote.ok_or_else(|| whole(text, "a text in quotes is expected"))?;
    let mut value = String::new();
    let mut rest = text.char_indices();
    rest.next();
    while let Some((at, c)) = rest.next() {
        match c {
            '\\' => value.push(escape(text, at, &mut rest)?),
            c if c == quote && rest.as_str().is_empty() => return Ok(value),
            c => value.push(c),
        }
    }
    Err(whole(text, "the closing quote is missing"))
}

/// A length of time: a number and one of `ns`, `us` or `µs`, `ms`, `s`, `m` and
/// `h`, as `700ms` or `1.5s`.
pub fn duration(text: &str) -> Result<Duration, LiteralError> {
    let unit_at = text
        .find(|c: char| c.is_alphabetic() && c != 'e' && c != 'E')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at_checked(unit_at).unwrap_or((text, ""));
    let seconds: f64 = match unit {
        "ns" => 1e-9,
        "us" | "µs" => 1e-6,
        "ms" => 1e-3,
        "s" => 1.0,
        "m" => 60.0,
        "h" => 3_600.0,
        _ => {
            let message = "a duration ends with `ns`, `us`, `ms`, `s`, `m` or `h`";
            return Err(problem(unit_at, text.len(), message));
        }
    };
    let too_large = || whole(text, "the duration is too long");
    // Whole numbers of a unit are exact.
    if let Ok(count) = int::<u64>(number) {
        let nanos = u128::from(count) * (seconds * 1e9).round() as u128;
        let secs = u64::try_from(nanos / 1_000_000_000).map_err(|_| too_large())?;
        return Ok(Duration::new(secs, (nanos % 1_000_000_000) as u32));
    }
    let count = float(number).map_err(|found| problem(0, unit_at, found.message))?;
    Duration::try_from_secs_f64(count * seconds).map_err(|_| too_large())
}
