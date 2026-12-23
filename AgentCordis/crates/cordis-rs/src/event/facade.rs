use crate::{Context, Dispatch, DispatchError, DispatchMode, Event};

/// The selected Context's event operations, corresponding to TS ctx.events.
#[derive(Clone, Copy)]
pub struct EventsService<'a> {
    context: &'a Context,
}

impl Context {
    /// 取得当前视图的事件操作入口。
    pub fn events(&self) -> EventsService<'_> {
        EventsService { context: self }
    }
}

impl EventsService<'_> {
    /// Check and bind callbacks without invoking them. The resulting dispatch
    /// owns its arguments and can outlive this borrowed facade.
    pub fn dispatch<E: Event>(
        &self,
        mode: DispatchMode,
        args: E::Args,
    ) -> Result<Dispatch<E>, DispatchError> {
        self.context
            .dispatch::<E>(self.context.routing.clone(), args, mode)
    }
}
