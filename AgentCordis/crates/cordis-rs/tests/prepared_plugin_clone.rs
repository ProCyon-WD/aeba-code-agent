use cordis_rs::{InjectSpec, Plugin, PluginRunContext, PreparedPlugin, Runtime};
use std::{
    convert::Infallible,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

struct NonCloneInput(Arc<AtomicUsize>);
struct Stateful(Arc<AtomicUsize>);
impl Plugin for Stateful {
    type Config = Rc<Arc<AtomicUsize>>;
    type Input = NonCloneInput;
    type PrepareError = Infallible;
    type ApplyError = Infallible;
    fn name(&self) -> &str {
        "prepared-clone"
    }
    fn prepare(&self, config: Self::Config) -> Result<Self::Input, Infallible> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(NonCloneInput((*config).clone()))
    }
    fn inject(&self, _: &Self::Input) -> InjectSpec {
        InjectSpec::none()
    }
    async fn apply(&self, _: PluginRunContext, input: &Self::Input) -> Result<(), Infallible> {
        input.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[tokio::test]
async fn clones_reuse_prepared_input_without_clone_or_send_bounds_on_raw_configuration() {
    let prepares = Arc::new(AtomicUsize::new(0));
    let applies = Arc::new(AtomicUsize::new(0));
    let prepared =
        PreparedPlugin::prepare(Stateful(prepares.clone()), Rc::new(applies.clone())).unwrap();
    let copy = prepared.clone();
    assert_eq!(prepared.identity(), copy.identity());
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let first = runtime.context().spawn(prepared).await.unwrap();
    let second = runtime.context().spawn(copy).await.unwrap();
    assert_ne!(first.state().fiber_id, second.state().fiber_id);
    assert_eq!(prepares.load(Ordering::SeqCst), 1);
    assert_eq!(applies.load(Ordering::SeqCst), 2);
    first.dispose().await.unwrap();
    assert_eq!(second.state().state, cordis_rs::FiberState::Active);
    second.dispose().await.unwrap();
}
