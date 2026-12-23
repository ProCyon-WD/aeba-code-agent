use cordis_rs::{Context, PluginRunContext, Service, ServiceVisibility};

struct Store;
impl Service for Store {
    const NAME: &'static str = "compile.directory";
}

fn invalid(context: Context, plugin: PluginRunContext) {
    let _ = context.lookup_service::<Store>();
    let _ = context.peek_service::<Store>(ServiceVisibility::Published);
    let _ = plugin.lookup_service::<Store>();
    let _ = plugin.peek_service::<Store>(ServiceVisibility::Published);
}

fn main() {}
