use configuration_and_feature_flags_contracts::settings::*;
use serde_json::json;
use std::str::FromStr;

#[test]
fn write_contract_requires_one_edit_form_and_target_layer_hash() {
    let h = LayerHash::from_bytes([7; 32]);
    let patch = WriteFields::patch(WritableSource::Project, h, Document::new());
    let valid = json!({"source":"projectSettings","hash":h,"patch":{}});
    assert_eq!(serde_json::to_value(&patch).unwrap(), valid);
    assert_eq!(
        serde_json::from_value::<WriteFields>(valid.clone()).unwrap(),
        patch
    );
    for bad in [
        json!({"source":"projectSettings","patch":{}}),
        json!({"source":"flagSettings","hash":h,"patch":{}}),
        json!({"source":"projectSettings","hash":h,"patch":null,"edits":[]}),
        json!({"source":"projectSettings","hash":h,"edits":null}),
        json!({"source":"projectSettings","hash":h,"patch":{},"edits":[]}),
        json!({"source":"projectSettings","hash":h}),
        json!({"source":"projectSettings","hash":h,"patch":{},"owner":"other"}),
    ] {
        assert!(serde_json::from_value::<WriteFields>(bad).is_err());
    }
    let duplicate = format!(
        r#"{{"source":"projectSettings","hash":"{h}","patch":{{"model":"a","model":"b"}}}}"#
    );
    assert!(serde_json::from_str::<WriteFields>(&duplicate).is_err());
    assert!(LayerHash::from_str(&"FF".repeat(32)).is_err());
    assert_eq!(h.to_string().parse::<LayerHash>().unwrap(), h);
}

#[test]
fn direct_layer_and_full_views_serialize_without_variant_envelope() {
    let layer = ConfigLayer {
        source: ConfigSource::Project,
        status: LayerStatus::Missing,
        values: None,
        hash: Some(LayerHash::from_bytes([0; 32])),
    };
    let hash = EffectiveHash::from_bytes([9; 32]);
    let nested = LayerConfigView {
        layer: layer.clone(),
        effective_hash: hash,
        diagnostics: vec![],
    };
    let value = serde_json::to_value(ConfigRead::Layer(nested.clone())).unwrap();
    assert_eq!(
        value,
        json!({"source":"projectSettings","status":"missing","hash":layer.hash,"effective_hash":hash})
    );
    assert_eq!(
        serde_json::from_value::<ConfigRead>(value).unwrap(),
        ConfigRead::Layer(nested)
    );
    let view = WorkspaceConfigView {
        effective: Document::new(),
        effective_hash: hash,
        layers: vec![layer],
        diagnostics: vec![],
    };
    let val = serde_json::to_value(ConfigRead::Workspace(view.clone())).unwrap();
    assert_eq!(val.get("diagnostics"), Some(&json!([])));
    assert_eq!(
        serde_json::from_value::<ConfigRead>(val).unwrap(),
        ConfigRead::Workspace(view)
    );
}

#[test]
fn full_and_layer_wire_views_preserve_large_decimal_values() {
    let digits = "9182736455463728191029384756.987654321";
    let hash = EffectiveHash::from_bytes([1; 32]);
    let values = format!(r#"{{"precise":{digits}}}"#);
    for input in [
        format!(
            r#"{{"effective":{values},"layers":[],"diagnostics":[],"effective_hash":"{hash}"}}"#
        ),
        format!(
            r#"{{"values":{values},"source":"projectSettings","status":"included","effective_hash":"{hash}"}}"#
        ),
    ] {
        let output = serde_json::from_str::<ConfigRead>(&input).unwrap();
        let document = match &output {
            ConfigRead::Workspace(view) => &view.effective,
            ConfigRead::Layer(view) => view.layer.values.as_ref().unwrap(),
        };
        assert_eq!(document["precise"].as_number().unwrap().as_str(), digits);
        assert!(serde_json::to_string(&output).unwrap().contains(digits));
    }
}

#[test]
fn path_segment_edits_round_trip_with_dotted_directory_keys() {
    let h = LayerHash::from_bytes([3; 32]);
    let edits = vec![
        SettingsEdit::SetPath {
            segments: vec![
                "projects".into(),
                "D:/Projects/my.repo".into(),
                "mcpServers".into(),
                "amcp".into(),
            ],
            value: json!({"command":"npx","args":["-y","srv"]}).into(),
        },
        SettingsEdit::RemovePath {
            segments: vec![
                "projects".into(),
                "D:/Projects/my.repo".into(),
                "hasTrustDialogAccepted".into(),
            ],
        },
    ];
    let write = WriteFields::edits(WritableSource::User, h, edits.clone());
    let encoded = serde_json::to_value(&write).unwrap();
    let decoded: WriteFields = serde_json::from_value(encoded).unwrap();
    assert_eq!(decoded, write);
    assert!(
        serde_json::from_value::<SettingsEdit>(json!({
            "SetPath": {"segments": ["projects"], "value": {}, "extra": 1}
        }))
        .is_err()
    );
}
