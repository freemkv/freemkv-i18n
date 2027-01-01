//! Advice in the command line's texts that has to be true in every language.

use serde_json::Value;

// Exit code 3 is for iso:// and null://, but only an iso:// output can use `--multipass`.
#[test]
fn the_damaged_exit_code_offers_multipass_for_iso_only() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let text = catalog["usage"]["exit_code"]["damaged"].as_str().unwrap();
        let advice = text.rsplit_once('—').expect("the advice after a dash").1;
        assert!(
            advice.contains("iso://") && advice.contains("--multipass"),
            "{}: {text}",
            path.display()
        );
    }
}
