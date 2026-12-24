//! A `*_one` string is shown for a count of exactly one, so where the language inflects it
//! must not be a copy of the plural.

use std::path::Path;

use serde_json::Value;

// Each key with the locales whose singular rightly reads like the plural: no number
// inflection, an invariant noun, or a "count: N" wording.
const KEYS: &[(&str, &[&str])] = &[
    (
        "gui.log.opened",
        &[
            "cs", "de", "hu", "id", "ja", "ko", "pl", "ru", "sk", "tr", "uk", "vi", "zh-hans",
            "zh-hant",
        ],
    ),
    (
        "gui.log.unreadable",
        &[
            "cs", "hu", "id", "ja", "ko", "pl", "ru", "sk", "tr", "uk", "vi", "zh-hans", "zh-hant",
        ],
    ),
    ("mux.excluded_header", &["id", "ja", "ko"]),
    (
        "mux.undelivered_header",
        &["id", "ja", "ko", "sv", "tr", "vi", "zh-hans", "zh-hant"],
    ),
];

fn text<'a>(catalog: &'a Value, key: &str) -> &'a str {
    key.split('.')
        .fold(catalog, |node, part| &node[part])
        .as_str()
        .unwrap_or_else(|| panic!("no string at {key}"))
}

#[test]
fn a_singular_string_is_not_a_copy_of_the_plural() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let mut copied = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let Some(code) = path
            .file_name()
            .and_then(|n| n.to_str()?.strip_suffix(".json"))
        else {
            continue;
        };
        let json = std::fs::read_to_string(&path).unwrap();
        let catalog: Value = serde_json::from_str(&json).unwrap();
        for (key, same) in KEYS {
            let one = text(&catalog, &format!("{key}_one"));
            if !same.contains(&code) && one == text(&catalog, key) {
                copied.push(format!("{code}: {key}_one"));
            }
        }
    }
    copied.sort();
    assert!(copied.is_empty(), "copies of the plural: {copied:#?}");
}
