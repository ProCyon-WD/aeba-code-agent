# cordis-rs 插件作者 changelog

## 未发布

- `LoaderPlugin` 支持静态宿主的空配置和预链接模块。宿主用 `PluginLoader::register_builtin` 登记普通工厂，由同一配置树管理；已有 DLL 和源码模块沿用普通 `Plugin` 写法。首次源码构建才捕获宿主构建产物，原生加载按需检查动态 Core。名称遮蔽会被拒绝；`Runtime::new` 仍不自动安装 Loader。用法见 [Loader README](crates/cordis-loader/README.md#启动空配置与统一装配)。
- 原生镜像默认累计上限从 64 提高到 512；宿主可用 `cordis_loader::set_native_image_limit(1024)` 调整为其他正数，不能低于已固定数量。满额仍可复用原路径，拒绝新增时保留现有实例。预算按不同路径计数，静态工厂不占名额；实例停止不返还名额，旧 DLL 保留到宿主进程退出。`native_image_diagnostics()` 提供当前预算和路径快照。
- `cordis_loader::Error` 新增 `stage`，区分构建、打开、准备、安装及回滚失败；结构体字面量需补充该字段。真实 DLL 回归分别断言编译失败、准备失败和安装/回滚失败，避免把任意替换失败误认为准备失败。
- 修复源码监听在原始 manifest 的依赖解析失败后静默漏掉路径依赖的问题。监听根目录复用实际构建的宿主锁定依赖图；离线索引仅有已撤回候选时，不影响已成功构建的本地依赖继续热更新。
- `PreparedPlugin` 支持无额外 Clone 约束的克隆，供宿主用原准备结果登记和恢复内置模块；共享原插件、输入与配置协议，各次安装仍有独立 Fiber。普通插件写法保持原状；当前固定镜像方案、更新流程与宿主责任见[原生 DLL 热更新](docs/native-hot-update.md)。

## 0.3.0 · 2026-12-02

本版相对 `v0.2.0` 收敛服务读取与事件快照入口，新增事件回调枚举、订阅者返回值收集和构建前依赖检查。普通插件仍实现 `Plugin`，通过 `PluginRunContext` 使用服务、事件和资源能力。

本次包含合入主线的 MR !1、!2、!3、!6，功能基线为 `7b3315476c0061941a679c8f0ed4cafd773c1316`。公开 API 存在不兼容变化，因此将 `cordis-rs` 从 0.2.0 升至 0.3.0。

| 同一 Git 标签 `v0.3.0` 中的包 | 版本 |
|---|---|
| `cordis-rs` | 0.3.0 |
| `cordis-plugin-sdk`，重导出运行时公开 API | 0.2.0 |
| `cordis-loader`，原生插件编译与加载 | 0.2.0 |
| `cordis-build`，新增的静态依赖构建工具 | 0.1.0 |

### 更新 Git 依赖

把已有依赖的 `tag = "v0.2.0"` 更新为 `tag = "v0.3.0"`。保持项目原有仓库 URL，所有 Cordis 包使用相同 URL 和标签，避免同一进程引入两份运行时类型。以下沿用仓库 README 的 SSH URL：

```toml
[workspace.dependencies]
cordis-rs = { git = "ssh://git@atomgit.com/rit-cac/CodeAgent-Cordis.git", tag = "v0.3.0", version = "0.3.0" }
cordis-plugin-sdk = { git = "ssh://git@atomgit.com/rit-cac/CodeAgent-Cordis.git", tag = "v0.3.0", version = "0.2.0" }
```

使用原生 Loader 的宿主同时更新 `cordis-loader` 到相同标签，包版本为 0.2.0。新增静态依赖检查时，在 `[build-dependencies]` 引入同标签的 `cordis-build`，包版本为 0.1.0。

如果现有项目以 `cordis-core` 作为依赖别名，保留别名并明确实际包名：

```toml
cordis-core = { package = "cordis-rs", git = "ssh://git@atomgit.com/rit-cac/CodeAgent-Cordis.git", tag = "v0.3.0", version = "0.3.0" }
```

`tag` 决定 Git 源码版本，`version` 校验包版本。修改后先运行 `cargo check --workspace --all-targets` 更新并验证 `Cargo.lock`，将锁文件与依赖声明一起提交；后续 CI 使用 `--locked`。仅修改 `version` 或继续沿用旧锁文件，不能完成标签升级。

### 必须迁移的 API

| 0.2.0 用法 | 0.3.0 迁移方式 |
|---|---|
| `ctx.lookup_service::<S>()` | 业务调用用 `ctx.get::<S>()`，通过返回的 `ServiceRef` 调用；目录反射用 `ctx.reflect().get::<S>(visibility)`。 |
| `ctx.peek_service::<S>(visibility)` | 改用 `ctx.reflect().get::<S>(visibility)`；原方法已收为内部实现。 |
| `ctx.select::<E>(routing)`、`ctx.prepare_dispatch::<E>(routing, args, mode)` | 执行事件时改用 `ctx.events().dispatch::<E>(mode, args)`；需要指定路由时先派生 `with_event_routing(routing)`。只查看监听目录时可用 `ctx.event_listeners()`。 |
| `EventDispatch<E>` 及其派发方法 | 该类型已收为内部实现。改用公开的 `Dispatch<E>`、普通 Context 事件原语或下文的回调入口。 |
| `EventDispatch::emit_parallel(args)` | 普通并发通知用 `ctx.parallel::<E>(args).await`；需要过滤时用 `Dispatch::filter(...).parallel().await`。 |

#### 服务业务调用与目录反射

例如，假设 `Tools` 实现 `Service`，提供同步 `count()` 和异步 `fetch()`：

```rust
let service = ctx.get::<Tools>()?;
let count = service.call(|tools, _caller| tools.count())?;
let value = service
    .call_async(|lease, _caller| async move { lease.fetch().await })
    .await?;
```

插件在 `inject` 中声明 `.require::<Tools>()` 或相应的可选依赖。若业务方法自身也返回 `Result`，同步调用用 `??`，异步调用用 `.await??`。`get` 返回的句柄绑定取得时的具体发布，不自动切换到换版后的实现。

沿用上例，诊断插件需要检查目录时使用：

```rust
use cordis_rs::{ServiceVisibility, sdk::PropertyContextExt};

let visible = ctx.reflect().get::<Tools>(ServiceVisibility::Published)?;
```

反射返回 `Result<Option<Arc<Tools>>, ServiceLookupError>`，不执行普通依赖读取控制链，也不提供 `ServiceRef::call/call_async` 的调用保护。需要保持旧 `lookup_service` 的“缺失时报错”行为时，显式处理 `None`。

#### 事件快照入口

例如，假设 `Notice` 是只发送通知的事件，原来的选择与派发写法：

```rust
ctx.select::<Notice>(routing)?.emit_parallel(args).await?;
```

升级为：

```rust
use cordis_rs::DispatchMode;

ctx.with_event_routing(routing)
    .events()
    .dispatch::<Notice>(DispatchMode::Parallel, args)?
    .filter(predicate)?
    .parallel()
    .await?;
```

不需要过滤时，省略 `.filter(predicate)?`。使用默认路由时，只省略 `.with_event_routing(routing)`，仍保留需要的 `.filter(predicate)?`。同时不需要指定路由和过滤时，才可简写为 `ctx.parallel::<Notice>(args).await?`。

原来的 `emit_parallel` 只调用 observer/callback 类监听；公开 `parallel` 使用统一回调契约，忽略所有成功返回值并聚合失败。依赖旧角色筛选行为的代码应显式过滤。已有 `Context::dispatch` 仍公开；常用入口 `emit/parallel/serial/bail/waterfall` 的用法不变。

### 新增：收集订阅者返回值

新增 `Context::events()` 与 `EventsService::dispatch::<E>(mode, args)`，对应 TS 的 `ctx.events.dispatch` 组合入口。它返回公开的 `Dispatch<E>`，在派发检查后绑定参数和监听，创建时不调用监听。

例如，假设 `Ask::Output` 是每个订阅者的回答，发出方可以并发调用并收集：

```rust
use cordis_rs::DispatchMode;

let replies: Vec<_> = ctx
    .events()
    .dispatch::<Ask>(DispatchMode::Parallel, input)?
    .collect()
    .await?;
```

- `collect()` 支持以 `Emit` 或 `Parallel` 模式创建的快照，按派发顺序返回有值的结果，不要求返回值实现 `Clone`。
- observer 与返回 `None` 的 responder 不占结果行；`Some(false)`、`Some(0)` 等具体回答保留。
- 某个回调失败时，仍等待其他回调结束，再返回聚合错误；成功值不会随错误一起返回。
- `parallel()` 继续忽略成功值；收集结果请使用 `collect()`。

需要逐个保留成功、无值和失败时，使用新增的 `Dispatch::into_callbacks()` 或直接迭代 `Dispatch`。以下并发示例需在项目中引入 `futures-util = "0.3"`：

```rust
use futures_util::future::join_all;

let callbacks = ctx
    .events()
    .dispatch::<Ask>(DispatchMode::Parallel, input)?
    .into_callbacks();
let results = join_all(callbacks.into_iter().map(|callback| async move {
    let info = callback.info();
    (info, callback.call().await)
}))
.await;
```

每个结果为 `Result<Option<Ask::Output>, CallbackFailure>`。`DispatchCallback::info()` 提供对应监听信息，`call(self)` 消费回调句柄，不能重复调用；mapper 与 middleware 需要 `waterfall`，直接调用会报错且不消费 `once`。

快照和未调用回调会保留对应监听所有者的资源，使用后及时调用或丢弃，避免持有它们等待同一所有者卸载。丢弃未调用回调不会消费 `once`。`call()` 与 `collect()` 在调用时启动工作，丢弃返回的等待对象不取消已启动工作。

### 新增：构建前检查静态依赖

新增官方 `cordis-build`：`check()` 检查显式装配计划并生成依赖树，`generate()` 在检查通过后生成类型化 `InjectSpec`。插件使用生成入口声明依赖，减少静态计划与实际依赖声明分离造成的偏差。

检查覆盖缺少或重复提供方、必需依赖环、逻辑 realm 与服务名称等声明；可选依赖不形成启动阻塞环。动态挂载、任意 Rust 配置分支和运行中发布变化仍由运行时处理。接入方法见[构建前依赖检查](docs/cordis-static-dependencies.md)。

### 原生插件重编译

本版升级后，原生动态插件需要与宿主、共享契约一起重新构建。包版本相同不代表 Rust ABI 相同；构建指纹仍会核验源码、工具链、feature 与构建选项。具体要求见[原生插件指南](docs/cordis-plugin-guide.md#同一套插件写法与源码热更新)。

### 升级检查

1. 更新所有 Cordis Git 依赖到同一 `v0.3.0` 标签并提交新锁文件。
2. 替换 `lookup_service/peek_service/select/prepare_dispatch/EventDispatch` 调用及导入。
3. 并发通知继续用 `parallel`；需要返回值时使用 `collect` 或回调迭代。
4. 运行插件的编译检查、服务调用与事件回归；原生宿主重编译对应插件和契约。

完整签名与生命周期约定继续从 [API 参考](docs/rust-cordis-api/index.html) 阅读。

## 0.2.0 · 2026-12-01

独立仓库首次发布：`cordis-rs 0.2.0`、`cordis-plugin-sdk 0.1.0`、`cordis-loader 0.1.0`。Git 标签为 `v0.2.0`。
