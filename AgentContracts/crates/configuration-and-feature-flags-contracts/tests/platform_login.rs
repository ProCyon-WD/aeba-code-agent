use configuration_and_feature_flags_contracts::config::{PlatformLoginMode, Profile};
use serde_json::json;

/// SDV for the unchanged serialized security settings of legacy snapshots.
#[test]
fn sdv_old_profile_snapshots_round_trip_without_a_login_field() {
    let old_security = json!({
        "require_signed_plugins": true,
        "enforce_policy": true,
        "reject_outside_workspace_links": true
    });
    let old_profile = json!({ "security": old_security });
    let profile: Profile = serde_json::from_value(old_profile.clone()).unwrap();
    assert_eq!(
        profile.security.platform_login.mode,
        PlatformLoginMode::Optional
    );
    assert_eq!(profile.security.platform_login.expected_provider_id, None);
    assert_eq!(
        serde_json::to_value(&profile).unwrap()["security"],
        old_profile["security"]
    );

    let explicitly_default: Profile = serde_json::from_value(json!({
        "security": { "platform_login": { "mode": "optional", "expected_provider_id": null } }
    }))
    .unwrap();
    assert_eq!(
        serde_json::to_value(&explicitly_default).unwrap()["security"],
        old_profile["security"]
    );
}
