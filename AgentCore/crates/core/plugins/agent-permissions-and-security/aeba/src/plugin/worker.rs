//! Schedule independently of the permission FIFO. Only the Core host owns
//! the model services. The CLI merely advances the durable request boundary.
use super::model;
use crate::{
    learning,
    store::{FILE, Store},
};
use cordis_plugin_sdk::{Context, PluginRunContext};
use std::{io, path::Path, time::Duration};

pub(super) fn start(ctx: &PluginRunContext, dir: &Path) -> io::Result<()> {
    let cancelled = ctx.cancellation();
    let context = ctx.context().clone();
    let dir = dir.to_owned();
    ctx.spawn_task(async move {
        loop {
            tokio::select! {
                biased;
                _ = cancelled.cancelled() => break,
                _ = async {
                    step(&context, &dir).await;
                    tokio::time::sleep(Duration::from_secs(2)).await;
                } => {}
            }
        }
    })
    .map_err(io::Error::other)?;
    Ok(())
}

pub(super) async fn step(context: &Context, dir: &Path) {
    let work = dir.to_owned();
    let claim = tokio::task::spawn_blocking(move || {
        if !work.join(FILE).exists() {
            return Ok(None);
        }
        Store::existing(&work)?.claim()
    })
    .await;
    let Ok(Ok(Some(batch))) = claim else {
        return;
    };
    let (outcome, usage) = match learning::prompt(&batch.samples) {
        Some(user) => match model::complete(context, learning::SYSTEM, &user).await {
            Ok((raw, usage)) => (
                learning::parse(&batch.samples, &raw).ok_or("invalid_response"),
                Some(usage),
            ),
            Err((code, usage)) => (Err(code), usage),
        },
        None => (Err("invalid_sample"), None),
    };
    let dir = dir.to_owned();
    let saved =
        tokio::task::spawn_blocking(move || Store::existing(&dir)?.finish(&batch, outcome, usage))
            .await;
    if !matches!(saved, Ok(Ok(()))) {
        tracing::warn!(target:"codeagent_approval", event="aeba_learn_storage", "aeba_learn_storage");
    }
}
