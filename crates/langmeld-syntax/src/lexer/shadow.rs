//! Finds tokens that are never read, because others win every text they match.

use std::collections::{HashMap, HashSet};

use regex_automata::Anchored;
use regex_automata::dfa::Automaton;

use super::spec::Matcher;
use super::{Lexer, Pattern, ScannerKind};

/// The bytes, in parts that are each alike for an ASCII identifier.
const PARTS: [std::ops::RangeInclusive<u8>; 9] = [
    0..=b'/',
    b'0'..=b'9',
    b':'..=b'@',
    b'A'..=b'Z',
    b'['..=b'^',
    b'_'..=b'_',
    b'`'..=b'`',
    b'a'..=b'z',
    b'{'..=u8::MAX,
];

/// Whether a text so far is an identifier.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Ident {
    Empty,
    Yes,
    No,
}

impl Ident {
    /// The same for the text with one more byte. Only ASCII counts, so a pattern that wins
    /// for other text is never said to lose, and one that does not may be missed.
    fn with(self, byte: u8) -> Self {
        let goes_on = match self {
            Ident::Empty => byte.is_ascii_alphabetic() || byte == b'_',
            Ident::Yes => byte.is_ascii_alphanumeric() || byte == b'_',
            Ident::No => false,
        };
        if goes_on { Ident::Yes } else { Ident::No }
    }
}

impl Lexer {
    /// The tokens declared with a pattern that lose every text they match, each with a
    /// token that wins one of them.
    pub(crate) fn shadowed(&self) -> Vec<(&str, &str)> {
        let is_pattern =
            |pattern: &Pattern| matches!(self.specs[pattern.spec].matcher, Matcher::Regex(_));
        let Some(dfa) = self.dfa.as_ref() else {
            return Vec::new();
        };
        let Some(start) = dfa.universal_start_state(Anchored::Yes) else {
            return Vec::new();
        };
        if !self.patterns.iter().any(is_pattern) {
            return Vec::new();
        }
        // Identifiers that the automaton does not read.
        let scanned = (self.scanners.iter())
            .filter(|scanner| matches!(scanner.kind, ScannerKind::XidIdent))
            .map(|scanner| Pattern {
                spec: scanner.spec,
                rank: 1,
            })
            .min_by_key(|pattern| pattern.spec);

        let mut winners: HashSet<usize> = HashSet::new();
        let mut beaten: HashMap<usize, usize> = HashMap::new();
        let mut seen = HashSet::from([(start, Ident::Empty)]);
        let mut pending = vec![(start, Ident::Empty)];
        while let Some((state, text)) = pending.pop() {
            let bytes = PARTS
                .into_iter()
                .flat_map(|part| dfa.byte_classes().representatives(part))
                .filter_map(|unit| unit.as_u8());
            let next = bytes
                .map(|byte| ((dfa.next_state(state, byte), text.with(byte)), true))
                .chain([((dfa.next_eoi_state(state), text), false)]);
            for ((state, longer), goes_on) in next {
                if dfa.is_dead_state(state) {
                    continue;
                }
                // Matches are reported one byte late, so this one is of `text`, which the
                // state alone does not tell.
                if dfa.is_match_state(state) {
                    let matched: Vec<Pattern> = (0..dfa.match_len(state))
                        .map(|i| self.patterns[dfa.match_pattern(state, i).as_usize()])
                        .chain(scanned.filter(|_| text == Ident::Yes))
                        .collect();
                    let best = matched.iter().map(|p| (p.rank, p.spec)).min();
                    let best = best.map_or(0, |(_, spec)| spec);
                    winners.insert(best);
                    for pattern in matched.iter().filter(|p| p.spec != best && is_pattern(p)) {
                        beaten.entry(pattern.spec).or_insert(best);
                    }
                }
                if goes_on && seen.insert((state, longer)) {
                    pending.push((state, longer));
                }
            }
        }

        let mut lost: Vec<(usize, usize)> = beaten
            .into_iter()
            .filter(|(spec, _)| !winners.contains(spec))
            .collect();
        lost.sort_unstable();
        lost.into_iter()
            .map(|(spec, best)| {
                (
                    self.specs[spec].name.as_str(),
                    self.specs[best].name.as_str(),
                )
            })
            .collect()
    }
}
