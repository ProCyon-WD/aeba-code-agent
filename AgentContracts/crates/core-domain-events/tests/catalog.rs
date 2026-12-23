use core_domain_events::*;
#[test]
fn unchanged_success_and_auxiliary_failure_are_distinct_from_revision_changes() {
    let update = ModelCatalogUpdated {
        provider_id: "fake".to_owned(),
        scope: Some("workspace".to_owned()),
        revision: 7,
        content_sha256: "ab".repeat(32),
    };
    let encoded = serde_json::to_value(&update).unwrap();
    assert_eq!(
        serde_json::from_value::<ModelCatalogUpdated<String>>(encoded).unwrap(),
        update
    );
    for (phase, outcome) in [
        (
            CatalogRefreshPhase::CatalogReady,
            CatalogRefreshOutcome::Success,
        ),
        (
            CatalogRefreshPhase::AuxiliaryReady,
            CatalogRefreshOutcome::Failed,
        ),
    ] {
        let done = ModelCatalogRefreshFinished {
            provider_id: update.provider_id.clone(),
            scope: update.scope.clone(),
            trigger: CatalogRefreshTrigger::ForceRefresh,
            refresh_id: "run-1".into(),
            revision: update.revision,
            phase,
            outcome,
        };
        let encoded = serde_json::to_value(&done).unwrap();
        assert_eq!(
            serde_json::from_value::<ModelCatalogRefreshFinished<String>>(encoded).unwrap(),
            done
        );
    }
}
