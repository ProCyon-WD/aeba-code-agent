//! 会话事实的进程内事件声明。

/// 会话域事实的 Cordis 事件类型：会话域在事务提交成功后 emit，
/// 供业务消费者订阅；SSE 公开发布仍需显式投影和已绑定的 Scope，不据此查询会话库。
///
/// `Event` 实现放在本 crate：`core-contracts` 不依赖 Cordis（客户端契约
/// 不得引入运行内核），类型与实现须同仓（孤儿规则）。
#[derive(Clone, Debug)]
pub struct SessionFactEvent {
    pub fact: core_contracts::sse_event::SessionFact,
}

impl cordis_rs::Event for SessionFactEvent {
    const NAME: &'static str = "codeagent.session_fact";
    type Args = Self;
    type Output = ();
}
