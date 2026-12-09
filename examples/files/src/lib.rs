//! Keeps a file it builds once: a table of the first 10,000 primes, in the plugin's own folder.
//!
//! Send `{"n": 100}`; the answer says `"prime":541`, with `"built":true` on the first call and
//! `"built":false` afterwards. The folder is the backend's current folder, and the file calls
//! are the ordinary ones.
//!
//! The one case to handle: the file is missing. It is on the first call, and it is again after
//! Arrumo emptied the folder because a call took it over its size. Build it again.

wit_bindgen::generate!({ world: "plugin", path: "../../wit" });

use std::fs;

const TABLE: &str = "primes.txt";
const PRIMES: usize = 10_000;

struct Primes;

impl Guest for Primes {
    fn invoke(input: String) -> String {
        let Some(n) = n_in(&input).filter(|n| (1..=PRIMES).contains(n)) else {
            return format!(r#"{{"error":"send {{\"n\": 1}} to {{\"n\": {PRIMES}}}"}}"#);
        };
        let (table, built) = match fs::read_to_string(TABLE) {
            Ok(table) if table.lines().count() == PRIMES => (table, false),
            // Missing, or cut short by a call that was stopped while it wrote.
            _ => {
                let table = table();
                if let Err(error) = fs::write(TABLE, &table) {
                    return format!(r#"{{"error":"could not keep the table: {error}"}}"#);
                }
                (table, true)
            }
        };
        let prime = table.lines().nth(n - 1).unwrap_or_default();
        format!(r#"{{"n":{n},"prime":{prime},"built":{built}}}"#)
    }
}

fn table() -> String {
    let mut primes: Vec<u32> = Vec::with_capacity(PRIMES);
    let mut candidate = 2;
    while primes.len() < PRIMES {
        if primes
            .iter()
            .take_while(|p| *p * *p <= candidate)
            .all(|p| candidate % p != 0)
        {
            primes.push(candidate);
        }
        candidate += 1;
    }
    primes.iter().map(|prime| format!("{prime}\n")).collect()
}

/// The `n` of `{"n": 100}`.
fn n_in(input: &str) -> Option<usize> {
    let rest = input
        .split_once(r#""n""#)?
        .1
        .trim_start()
        .strip_prefix(':')?;
    let digits: String = rest
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

export!(Primes);
