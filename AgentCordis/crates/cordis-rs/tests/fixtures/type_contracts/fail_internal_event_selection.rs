use cordis_rs::{Context, DispatchMode, Event, EventRouting};
fn select<E: Event>(ctx: &Context, args: E::Args) {
    let _ = ctx.select::<E>(EventRouting::Broadcast);
    let _ = ctx.prepare_dispatch::<E>(EventRouting::Broadcast, args, DispatchMode::Emit);
}
fn main() {}
