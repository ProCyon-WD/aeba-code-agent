//! 只在真实工具调用未命中任何原生规则时补充规则票。直接构造的 FrozenToolCall
//! 没有运行时身份，不能仅凭参数中的字段启用此入口。交互身份按宿主启动方式和
//! 主代理继承关系判定，不能据此确认本次输入来自人还是同一主代理的 SDK 提交。
use super::{
    check_path_in_working_directory::WorkingDirectories,
    check_permission_path_safety::check_permission_path_safety,
};
use crate::contracts::permission::{DecisionVote, Evaluation, PermissionPolicy};
use cordis_plugin_sdk::Context;
use futures_util::FutureExt;
use permission_contracts::{
    PermissionRuleFallback, PermissionRuleFallbackService, RuleFallbackDecision,
    RuleFallbackRequest,
};
use std::{panic::AssertUnwindSafe, path::Path, sync::Arc, time::Duration};
use tokio::time::Instant;
use tool_execution_contracts::ToolPolicyInput;

const FALLBACK_TIMEOUT: Duration = Duration::from_millis(250);

/// 与模型可见的调用资料分开传递，避免把来源或代理身份编码到模型参数。
pub(super) struct ToolEvaluation<'a> {
    pub input: &'a ToolPolicyInput,
    pub is_recheck: bool,
}

impl ToolEvaluation<'_> {
    fn request(&self, eval: &Evaluation) -> Option<RuleFallbackRequest> {
        let input = self.input;
        let origin = input.origin();
        let caller = input.caller();
        let identity = origin.identity()?;
        if identity.is_descendant()
            // 主代理默认不带来源。团队 leader 虽无父代理，仍有单独的来源标签。
            || identity.source.is_some()
            || identity.parent_session_id.is_some()
            || identity.main_session_id != identity.session_id
            || identity.main_agent_id != identity.agent_id
            || &identity.agent_id != caller.agent_id()
            || &identity.session_id != caller.session_id()
            || origin.session_id() != Some(caller.session_id())
            || identity.agent_id.as_str().is_empty()
            || identity.session_id.as_str().is_empty()
            || identity.session_id.as_str() != eval.session.session_id
            || origin.subject_id().as_str().is_empty()
            || input.call().call_id.as_str().is_empty()
            || input.registration().reference().name() != &input.call().name
            || input.is_read_only()
            || input.cancellation().is_cancelled()
        {
            return None;
        }
        let directory = eval.session.session_paths.working_directory.as_ref()?;
        let subject = input.registration().subject_path()?;
        if !directory.is_absolute() || subject.trim().is_empty() {
            return None;
        }
        // 跟权限引擎使用相同的会话目录，保留原路径供扩展检查符号链接等路径边界。
        let target_path = directory.join(subject);
        if !target_path.is_absolute()
            || eval
                .request
                .input
                .get("resolvedFilePath")?
                .as_str()
                .map(Path::new)
                != Some(target_path.as_path())
        {
            return None;
        }
        Some(RuleFallbackRequest {
            subject_id: origin.subject_id().to_string(),
            workspace_id: origin.workspace_id().map(ToString::to_string),
            session_id: identity.session_id.to_string(),
            agent_id: identity.agent_id.to_string(),
            run_id: origin.run_id().map(str::to_owned),
            turn_id: eval.request.turn_id.clone(),
            call_id: input.call().call_id.to_string(),
            mode_id: eval.session.binding.mode_id.clone(),
            tool_name: input.call().name.as_str().to_owned(),
            tool_source: input.registration().source().as_str().to_owned(),
            target_path,
            working_directory: directory.clone(),
            is_read_only: input.is_read_only(),
            overwrite: eval
                .request
                .input
                .get("overwrite")
                .and_then(serde_json::Value::as_bool),
            is_recheck: self.is_recheck,
        })
    }

    pub(super) fn observe_rejection(&self, context: &Context, eval: &Evaluation) {
        if !self.is_recheck
            && let Some(request) = self.request(eval)
            && let Ok(service) = context.lease_visible::<PermissionRuleFallbackService>()
        {
            // 观察失败不得中断原生询问，也不能改变已有的规则票。
            let _ = std::panic::catch_unwind(AssertUnwindSafe(|| {
                service.call(|provider| provider.observe_rejection(&request))
            }));
        }
    }

    pub(super) async fn fallback_allows(
        &self,
        context: &Context,
        eval: &Evaluation,
        policies: &[Arc<dyn PermissionPolicy>],
        directories: &WorkingDirectories,
    ) -> bool {
        let Some(request) = self.request(eval) else {
            return false;
        };
        let Some(policy) = policies.first() else {
            return false;
        };
        if !alternate_paths_unmatched(eval, &request, policy.as_ref()).await {
            self.observe_rejection(context, eval);
            return false;
        }
        // 即便当前模式通常会忽略路径询问，也不允许扩展在这类询问上提前给出允许。
        // 模式判断之后仍执行正式的路径检查。
        if !check_permission_path_safety(DecisionVote::Allow, eval, policies, directories, true)
            .await
            .is_ok_and(|result| result.vote == DecisionVote::Allow)
        {
            return false;
        }
        let deadline = (Instant::now() + FALLBACK_TIMEOUT).min(self.input.deadline().into());
        if deadline <= Instant::now() {
            return false;
        }
        // 可选回退服务按调用获取租约。通过 InjectSpec 绑定会在热插拔时重装权限插件，
        // 连带丢弃仍然有效的会话和运行规则。租约仅在本次有时限的调用中持有。
        let Ok(service) = context.lease_visible::<PermissionRuleFallbackService>() else {
            return false;
        };
        let call =
            service.call_async(move |service| async move { service.evaluate(&request).await });
        let result = tokio::time::timeout_at(deadline, AssertUnwindSafe(call).catch_unwind()).await;
        matches!(result, Ok(Ok(Ok(RuleFallbackDecision::Allow))))
            && !self.input.cancellation().is_cancelled()
            && Instant::now() < deadline
    }
}

// 文件规则原生只匹配调用使用的文本。仅在扩展候选上，以另一种路径写法再次查证。
// 若命中或判断失败就放弃补票，不能将另一写法的命中直接变成原生层的允许或拒绝。
async fn alternate_paths_unmatched(
    eval: &Evaluation,
    request: &RuleFallbackRequest,
    policy: &dyn PermissionPolicy,
) -> bool {
    let absolute = request
        .target_path
        .components()
        .collect::<std::path::PathBuf>();
    let Ok(relative) = absolute.strip_prefix(&request.working_directory) else {
        return false;
    };
    let input = &eval.request.input;
    let key = if input.get("file_path").is_some() {
        "file_path"
    } else {
        "path"
    };
    let original = input.get(key).and_then(serde_json::Value::as_str);
    for path in [absolute.as_path(), relative] {
        let Some(path) = path.to_str() else {
            return false;
        };
        if original == Some(path) {
            continue;
        }
        let mut alternate = eval.clone();
        alternate.request.input[key] = path.into();
        if !matches!(policy.evaluate_match(&alternate).await, Ok(None)) {
            return false;
        }
    }
    true
}
