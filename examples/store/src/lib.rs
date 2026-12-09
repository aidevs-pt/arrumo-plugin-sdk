//! Counts how often each name was sent, in the plugin's own store.
//!
//! Send `{"name": "intro"}`; the answer is `{"name": "intro", "count": 3}` on the third call
//! in the same workspace. The count is kept only when the call answers.

wit_bindgen::generate!({ world: "sandboxed-plugin", path: "../../wit" });

use arrumo::plugin::store;

struct Counter;

impl Guest for Counter {
    fn invoke(input: String) -> String {
        let Some(name) = name_in(&input) else {
            return r#"{"error":"send {\"name\": \"...\"} with letters, digits, - or _"}"#.into();
        };
        let key = format!("count/{name}");
        let count = store::get(&key)
            .and_then(|bytes| String::from_utf8(bytes).ok()?.parse::<u64>().ok())
            .unwrap_or(0)
            + 1;
        match store::set(&key, count.to_string().as_bytes()) {
            Ok(()) => format!(r#"{{"name":"{name}","count":{count}}}"#),
            Err(error) => format!(r#"{{"error":"{error:?}"}}"#),
        }
    }
}

/// The `name` of `{"name": "..."}`, when it is safe to use in a key and in the answer as is.
fn name_in(input: &str) -> Option<&str> {
    let rest = input
        .split_once(r#""name""#)?
        .1
        .trim_start()
        .strip_prefix(':')?;
    let name = rest.trim_start().strip_prefix('"')?.split_once('"')?.0;
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    (!name.is_empty() && name.len() <= 64 && name.chars().all(plain)).then_some(name)
}

export!(Counter);
