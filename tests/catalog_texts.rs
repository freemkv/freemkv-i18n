//! What the shipped texts themselves must say, checked in every language.

use freemkv_i18n::{SHIPPED_CODES, bundled_locale_json};
use serde_json::Value;

fn catalogs() -> impl Iterator<Item = (&'static str, Value)> {
    SHIPPED_CODES.iter().map(|&code| {
        let json = bundled_locale_json(code).expect("a shipped code is bundled");
        (
            code,
            serde_json::from_str(json).expect("bundled catalog parses"),
        )
    })
}

fn text<'a>(catalog: &'a Value, key: &str) -> &'a str {
    key.split('.')
        .fold(catalog, |node, part| &node[part])
        .as_str()
        .unwrap_or_else(|| panic!("no string at {key}"))
}

// Exit code 3 is for iso:// and null://, but only an iso:// output can use `--multipass`.
#[test]
fn the_damaged_exit_code_offers_multipass_for_iso_only() {
    for (code, catalog) in catalogs() {
        let damaged = text(&catalog, "usage.exit_code.damaged");
        let advice = damaged.rsplit_once('—').expect("the advice after a dash").1;
        assert!(
            advice.contains("iso://") && advice.contains("--multipass"),
            "{code}: {damaged}"
        );
    }
}

// Each `*_one` key's plural, with the locales whose singular rightly reads like it: no number
// inflection, an invariant noun, or a "count: N" wording.
const PLURALS: &[(&str, &[&str])] = &[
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

// A `*_one` string is shown for a count of exactly one, so where the language inflects it must
// not be a copy of the plural.
#[test]
fn a_singular_string_is_not_a_copy_of_the_plural() {
    let mut copied = Vec::new();
    for (code, catalog) in catalogs() {
        for (key, same) in PLURALS {
            let one = text(&catalog, &format!("{key}_one"));
            if !same.contains(&code) && one == text(&catalog, key) {
                copied.push(format!("{code}: {key}_one"));
            }
        }
    }
    copied.sort();
    assert!(copied.is_empty(), "copies of the plural: {copied:#?}");
}

// The front ends put the localized "Error: E<code>" in front of an error's text, so a text
// that starts with its own "Error:" shows it twice.
#[test]
fn no_error_text_starts_with_its_own_error_label() {
    let mut doubled = Vec::new();
    for (code, catalog) in catalogs() {
        let label = text(&catalog, "error.level_error");
        for (key, value) in catalog["error"].as_object().expect("error block") {
            let coded = key
                .strip_prefix('E')
                .is_some_and(|d| d.parse::<u32>().is_ok());
            let rest = value.as_str().and_then(|t| t.strip_prefix(label));
            if coded && rest.is_some_and(|r| r.trim_start().starts_with([':', '：'])) {
                doubled.push(format!("{code} {key}"));
            }
        }
    }
    assert!(doubled.is_empty(), "{doubled:?}");
}

// `freemkv info -v` shows what a disc's AACS files say about it. A serial number can name its
// owner's copy, and the output is pasted into public reports: every language has the warning.
#[test]
fn the_facts_of_an_aacs_disc_have_a_text_in_every_language() {
    const TEXTS: &[(&str, &[&str])] = &[
        ("copy_never", &[]),
        ("copy_once", &[]),
        ("copy_no_more", &[]),
        ("copy_free", &[]),
        ("copy_encrypted", &[]),
        ("copy_unknown", &[]),
        ("analog_reduced", &[]),
        ("analog_none", &[]),
        ("analog_protected", &[]),
        ("server_titles", &["{count}"]),
        ("certificate", &["{id}"]),
        ("bdj_root", &["{hash}"]),
        ("revoked_hosts", &["{count}", "{version}"]),
        ("revoked_drives", &["{count}", "{version}"]),
        ("serial", &["{serial}"]),
    ];
    for (code, catalog) in catalogs() {
        for (key, holes) in TEXTS {
            let fact = text(&catalog, &format!("disc.aacs_{key}"));
            for hole in *holes {
                assert!(fact.contains(hole), "{code}: {key}: {fact}");
            }
        }
        let serial = text(&catalog, "disc.aacs_serial");
        let warning = serial.split_once("{serial}").unwrap().1;
        assert!(warning.chars().count() > 10, "{code}: {serial}");
    }
}
