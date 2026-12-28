//! A process-wide cache of compiled regexes, keyed by the pattern text.
//!
//! Compiling a `regex::Regex` (building its NFA and lazily its DFA) costs
//! far more than matching with it, and the flavor preprocessors parse the
//! same input with the same patterns on every call. A `Regex::new` inside
//! a parse path was the dominant per-parse cost on the benchmark
//! throughput probe (the sample profile is regex-automata's compiler).
//!
//! `Regex` is reference-counted internally, so `clone` is cheap: a cache
//! hit hands back a clone that behaves exactly like a fresh compile.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use regex::Regex;

/// The compiled regex for `pattern`, compiled once per process.
///
/// Panics on an invalid pattern (the call sites' patterns are literals
/// or fixed `format!` shapes — a bad one is a bug).
pub fn cached_regex(pattern: &str) -> Regex {
    static CACHE: OnceLock<Mutex<HashMap<String, Regex>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let guard = cache.lock().expect("the regex cache lock");
    if let Some(compiled) = guard.get(pattern) {
        return compiled.clone();
    }
    drop(guard);
    let compiled =
        Regex::new(pattern).unwrap_or_else(|err| panic!("invalid regex {pattern:?}: {err}"));
    cache
        .lock()
        .expect("the regex cache lock")
        .insert(pattern.to_string(), compiled.clone());
    compiled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_same_compiled_pattern() {
        let a = cached_regex(r"\d+");
        let b = cached_regex(r"\d+");
        assert!(a.is_match("12"));
        assert!(b.is_match("12"));
        assert_eq!(a.as_str(), b.as_str());
    }
}
