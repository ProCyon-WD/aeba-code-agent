use cordis_rs::Service;
use core_contracts::ModelRouteScope;
use model_access_contracts::services::{
    CatalogContribution, CatalogContributor, CatalogContributorService,
};

struct Fake;
impl CatalogContributor for Fake {
    fn contribute(&self, _scope: Option<&ModelRouteScope>) -> CatalogContribution {
        CatalogContribution {
            provider_id: "fake".into(),
            ..Default::default()
        }
    }
}

#[test]
fn contributor_service_preserves_the_default_refresh_behavior() {
    let service = CatalogContributorService(vec![std::sync::Arc::new(Fake)]);
    assert_eq!(
        CatalogContributorService::NAME,
        "codeagent.model.catalog.contributor"
    );
    let before = service.0[0].contribute(None);
    service.0[0].refresh_if_cold(None, true);
    assert_eq!(service.0[0].contribute(None), before);
}

#[test]
fn legacy_contributors_receive_only_explicit_force_and_keep_the_scope() {
    use model_access_contracts::services::{
        CatalogRefreshRequest, CatalogRefreshTrigger as Trigger, RefreshDisposition,
    };
    #[derive(Default)]
    struct Legacy(std::sync::Mutex<Vec<(Option<ModelRouteScope>, bool)>>);
    impl CatalogContributor for Legacy {
        fn contribute(&self, _: Option<&ModelRouteScope>) -> CatalogContribution {
            Default::default()
        }
        fn refresh_if_cold(&self, scope: Option<&ModelRouteScope>, force: bool) {
            self.0.lock().unwrap().push((scope.cloned(), force));
        }
    }
    let source = Legacy::default();
    assert!(source.refresh_scopes().is_empty());
    let scope = Some(ModelRouteScope::new(
        "owner".to_owned(),
        Some("workspace".to_owned()),
    ));
    for trigger in [
        Trigger::ListModels,
        Trigger::IdleTimer,
        Trigger::ForceRefresh,
    ] {
        assert_eq!(
            source.refresh(CatalogRefreshRequest {
                scope: scope.clone(),
                trigger,
                refresh_id: format!("{trigger:?}")
            }),
            RefreshDisposition::Completed
        );
    }
    assert_eq!(
        *source.0.lock().unwrap(),
        vec![
            (scope.clone(), false),
            (scope.clone(), false),
            (scope, true)
        ]
    );
}

#[test]
fn pending_completion_preserves_scope_and_request_identity() {
    use model_access_contracts::services::{
        CatalogRefreshOutcome, CatalogRefreshPhase, CatalogRefreshTrigger,
        ModelCatalogRefreshFinished,
    };
    let done = ModelCatalogRefreshFinished {
        scope: Some(ModelRouteScope::new("owner".to_owned(), None)),
        provider_id: "fake".into(),
        trigger: CatalogRefreshTrigger::ForceRefresh,
        refresh_id: "request".into(),
        phase: CatalogRefreshPhase::CatalogReady,
        outcome: CatalogRefreshOutcome::Success,
        revision: 42,
    };
    let encoded = serde_json::to_vec(&done).unwrap();
    assert_eq!(
        serde_json::from_slice::<ModelCatalogRefreshFinished>(&encoded).unwrap(),
        done
    );
}
