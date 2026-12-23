use model_access_contracts::inference::{CallControls, TransportPreference};
use serde_json::json;

#[test]
fn call_controls_keep_explicit_false_and_auto_distinct_from_omission() {
    let omitted: CallControls = serde_json::from_value(json!({})).unwrap();
    assert_eq!(omitted.enable_prompt_caching, None);
    assert_eq!(omitted.skip_cache_write, None);
    assert_eq!(omitted.transport, None);

    let explicit = json!({
        "enablePromptCaching": false,
        "skipCacheWrite": false,
        "transport": "auto"
    });
    let controls: CallControls = serde_json::from_value(explicit.clone()).unwrap();
    assert_eq!(controls.enable_prompt_caching, Some(false));
    assert_eq!(controls.skip_cache_write, Some(false));
    assert_eq!(controls.transport, Some(TransportPreference::Auto));

    let serialized = serde_json::to_value(controls).unwrap();
    assert_eq!(
        serialized["enablePromptCaching"],
        explicit["enablePromptCaching"]
    );
    assert_eq!(serialized["skipCacheWrite"], explicit["skipCacheWrite"]);
    assert_eq!(serialized["transport"], explicit["transport"]);
}
