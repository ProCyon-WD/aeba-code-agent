use configuration_and_feature_flags_contracts::FileSystemProfile;
use serde_json::{from_value, json};

#[test]
fn existing_profiles_keep_their_read_limit_and_receive_the_diff_default() {
    let profile: FileSystemProfile = from_value(json!({"max_text_bytes": 4096_usize})).unwrap();
    assert_eq!(profile.max_text_bytes, 4096);
    assert_eq!(profile.diff_basis_max_bytes, 10 * 1024 * 1024);

    let profile: FileSystemProfile =
        from_value(json!({"diff_basis_max_bytes": 512_usize})).unwrap();
    assert_eq!(profile.max_text_bytes, 16 * 1024 * 1024);
    assert_eq!(profile.diff_basis_max_bytes, 512);
}
