use super::error_codes::LIBFREEMKV_ERROR_CODES;
use super::*;

// EVERY error code libfreemkv can raise must have a non-empty English string.
#[test]
fn libfreemkv_error_codes_all_have_english_strings() {
    let en = english_catalog();
    let mut missing = Vec::new();
    for (code, name) in LIBFREEMKV_ERROR_CODES {
        let key = format!("error.E{code}");
        match lookup_in(en, &key) {
            Some(s) if !s.trim().is_empty() => {}
            _ => missing.push(format!("E{code} ({name})")),
        }
    }
    assert!(
        missing.is_empty(),
        "{} libfreemkv error code(s) have no English string in en.json, so they \
             render to the user as the literal key path: {:?}",
        missing.len(),
        missing
    );
}

// The reverse direction: an error.EXXXX key in en.json matching no
// libfreemkv code is a typo, or a retired code translators still maintain.
#[test]
fn en_json_has_no_error_key_for_a_code_that_does_not_exist() {
    let en = english_catalog();
    let known: Vec<u32> = LIBFREEMKV_ERROR_CODES.iter().map(|(c, _)| *c).collect();
    let mut orphans = Vec::new();
    for key in en["error"].as_object().expect("error block").keys() {
        if let Some(digits) = key.strip_prefix('E')
            && let Ok(code) = digits.parse::<u32>()
            && !known.contains(&code)
        {
            orphans.push(key.clone());
        }
    }
    assert!(
        orphans.is_empty(),
        "en.json has error string(s) for code(s) libfreemkv cannot raise: {orphans:?}"
    );
}
