//! A `*_one` string is shown for a count of exactly one, so where the language inflects it
//! must not be a copy of the plural.

use std::path::Path;

use serde_json::Value;

const ALL: &[&str] = &[
    "ca", "cs", "da", "de", "el", "en", "es", "es-419", "fi", "fr", "hu", "id", "it", "ja", "ko",
    "nl", "no", "pl", "pt", "pt-br", "ro", "ru", "sk", "sv", "tr", "uk", "vi", "zh-hans",
    "zh-hant",
];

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
    for code in ALL {
        let json = std::fs::read_to_string(dir.join(format!("{code}.json"))).unwrap();
        let catalog: Value = serde_json::from_str(&json).unwrap();
        for (key, same) in KEYS {
            let one = text(&catalog, &format!("{key}_one"));
            if !same.contains(code) && one == text(&catalog, key) {
                copied.push(format!("{code}: {key}_one"));
            }
        }
    }
    assert!(copied.is_empty(), "copies of the plural: {copied:#?}");
}
