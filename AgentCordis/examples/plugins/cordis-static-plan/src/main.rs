use cordis_rs::{InjectSpec, Plugin, PluginRunContext, Runtime, Service};
use std::{convert::Infallible, io, sync::Arc};

type ExampleResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

struct Storage;
impl Service for Storage {
    const NAME: &'static str = "example.storage";
}

mod checked {
    include!(concat!(env!("OUT_DIR"), "/dependencies.rs")); // 构建时检查并生成依赖声明
}

struct ExamplePlugin(&'static str);
impl Plugin for ExamplePlugin {
    type Config = ();
    type Input = ();
    type PrepareError = Infallible;
    type ApplyError = io::Error;

    fn name(&self) -> &str {
        self.0
    }
    fn prepare(&self, _: ()) -> Result<(), Infallible> {
        Ok(())
    }
    fn inject(&self, _: &()) -> InjectSpec {
        checked::inject(self.0, |_, _| unreachable!("this plan uses root realms")) // 与静态检查使用同一份计划
    }
    async fn apply(&self, ctx: PluginRunContext, _: &()) -> Result<(), io::Error> {
        match self.0 {
            "storage" => {
                ctx.provide(Arc::new(Storage)).map_err(io::Error::other)?;
            }
            "tools" => {
                let _storage = ctx.get::<Storage>().map_err(io::Error::other)?;
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExampleResult {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let declared = checked::inject("tools", |_, _| unreachable!()).entries();
    assert_eq!(declared.len(), 1);
    assert_eq!(declared[0].name, Storage::NAME);
    assert!(declared[0].required);
    let ctx = runtime.context();
    let tools = ctx.plugin(ExamplePlugin("tools"), ()).await?; // 允许先挂载消费者，等待服务
    let mut storage = None;
    let activation: ExampleResult = async {
        if tools.state().state != cordis_rs::FiberState::Pending {
            return Err(
                io::Error::other("tools must be Pending before storage publication").into(),
            );
        }
        storage = Some(ctx.plugin(ExamplePlugin("storage"), ()).await?);
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while tools.state().state != cordis_rs::FiberState::Active {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        })
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "tools did not activate after storage publication",
            )
        })?;
        Ok(())
    }
    .await;
    let mut errors: Vec<_> = activation
        .err()
        .map(|error| format!("activation failed: {error}"))
        .into_iter()
        .collect();
    // 清理两实例并检查报告后，再返回激活或清理错误。
    for (name, handle) in
        std::iter::once(("tools", &tools)).chain(storage.as_ref().map(|handle| ("storage", handle)))
    {
        match handle.dispose().await {
            Ok(report)
                if report.cleanup_failures.is_empty()
                    && report.final_snapshot.state == cordis_rs::FiberState::Disposed => {}
            Ok(report) => errors.push(format!("{name} cleanup failed: {report:?}")),
            Err(error) => errors.push(format!("{name} disposal failed: {error}")),
        }
    }
    if !errors.is_empty() {
        return Err(io::Error::other(errors.join("; ")).into());
    }
    println!("checked plan: storage and tools are active and disposed cleanly");
    Ok(())
}
