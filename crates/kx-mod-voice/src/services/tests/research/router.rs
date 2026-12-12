//! `OpenRouter`'s keep-nothing switch as its ZDR endpoint list, read 2026-11-22 and again 2026-12-10, gives it: the
//! switch sends `provider.zdr`, and only a model with no ZDR endpoint is refused while it is on. Its key test reads the
//! two fields its key reference, read 2026-11-23, names for a management key.

use super::*;

/// The shipped row.
fn router() -> &'static Service {
    shipped().get("openrouter").unwrap()
}

/// Its models that no ZDR endpoint serves, so keep-nothing refuses them: GPT Transcribe (list read 2026-11-22), and
/// Qwen-Audio, which only Alibaba Cloud Int. hosts (list read 2026-12-10). Voxtral's and MAI's hosts keep nothing.
const NO_ZDR: [&str; 2] = ["openai/gpt-transcribe", "qwen/qwen-audio-3.1-asr-flash"];
/// Its key reply's fields, each "Whether this is a management key", the second deprecated.
const ADMIN: [&str; 2] = ["data.is_management_key", "data.is_provisioning_key"];

#[test]
fn only_openrouters_forms_read_its_two_management_key_fields() {
    for row in shipped().rows() {
        let want: &[&str] = if row.id == "openrouter" { &ADMIN } else { &[] };
        for keep in [false, true] {
            if let CloudShape::Form(form) = row.shape_for(keep) {
                assert_eq!(form.admin, want, "{}", row.id);
            }
        }
    }
}

#[test]
fn openrouters_keep_nothing_switch_sends_its_zero_data_retention_field() {
    let keep = router().keep.as_ref();
    let field = keep.map(|f| (f.name.as_str(), f.value.as_str()));
    assert_eq!(field, Some(("provider", r#"{"zdr":true}"#)));
}

#[test]
fn keep_nothing_refuses_only_the_models_no_zdr_endpoint_serves() {
    let kept = router().models.iter().filter(|m| m.keeps);
    let ids: Vec<&str> = kept.map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids, NO_ZDR,
        "Voxtral's Mistral and MAI's Azure endpoints keep nothing"
    );
}
