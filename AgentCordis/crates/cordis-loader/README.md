# Cordis Loader

插件作者使用 `cordis-rs::Plugin` 和 `PluginRunContext`，一方和三方采用同一写法。本 crate 供宿主使用，负责把普通 Rust library 插件编译并挂入运行中的 Cordis。插件不依赖本 crate，也不编写 Worker 协议或动态库导出函数。

插件导出普通工厂，例如 `pub fn plugin() -> Greeting`；这是加载入口，插件主体仍是原来的 `Plugin`。默认从 JSON 配置反序列化原 `Config`，再调用原 `prepare`。需要自行转换配置时，可选择返回 `PreparedPlugin<P>` 的普通工厂。可编译示例在 `examples/plugins/cordis-plugin`，不是另一种 Plugin trait。

宿主显式安装 `LoaderPlugin`，再由配置树统一管理业务模块。`Runtime::new()` 只建立运行域和内建日志服务，不自动安装 Loader；`cordis-rs::loader` 是内核中的控制器与模块接口，`cordis-loader` 是使用这些接口的宿主插件，依赖方向不反转。

`LoaderPlugin` 发布 `PluginLoader`、`LiveLoader` 和 `TreeLoader`。宿主用 `register_builtin` 登记已链接的模块，用 `register_module` 登记预编译原生产物，用 `register_source` 登记需要本机构建的源码。内置表示随宿主分发，是否能引入新的机器码由部署方式决定；静态工厂可以统一管理生命周期，但更新实现仍需独立模块。

`load`、`replace`、`unload` 及 `watch`、`watch_directory` 保留源码开发入口。开发启动入口与配置见 [插件指南](../../docs/cordis-plugin-guide.md#同一套插件写法与源码热更新)。

源码监听复用实际构建在宿主锁文件下解析的依赖根目录。依赖解析成功后，本地路径依赖即纳入监听，编译失败后只修改依赖源码也会触发重试。监听用本轮构建的输入快照识别后续编辑，依赖目录加入监听本身不会触发换版。真实 DLL 回归见 [watch_dependency_host.rs](examples/watch_dependency_host.rs)。

`LoaderPlugin` 同时发布管理同一实际控制器的 `TreeLoader`。宿主用 `register_source` 登记名称与 `BuildSpec`，导入时编译原插件，源码依赖失效后重新构建；也可用 `register_module` 登记已有不可变产物、Cargo manifest 和依赖来源。`module_catalog` 提供命名空间、异步导入、模块图和失效传播，执行由 `NativeModuleProvider` 完成。`configuration()` 提供具名配置树的增删改、include 刷新、冲突保存及运行协调；停用项只准备配置，启用后才调用原插件。跨控制器移动采用清理与重新装配，失败报告和源树恢复可查询，不保证保留 Fiber ID。

内部构建器生成模块入口、复用宿主实际 Core/契约产物并检查兼容性；`__private` 只供生成代码使用，不是作者 SDK。原 `cordis-worker-sdk` 已撤除。已有应用 Worker 的协议与沙箱仍由应用管理。

预链接模块和空配置可在静态宿主运行。原生模块仍要求受信任代码、同一工具链和动态 Core；只有源码编译首次发生时才捕获并复用宿主 Cargo 产物，单纯安装 Loader 或导入已有产物不要求构建缓存。它不是稳定 Rust ABI 或沙箱；注册表默认累计固定最多 512 个不同镜像路径，包含活跃镜像。同路径复用，准备或安装失败也可能占用名额。正式更新分发、无限换版、状态迁移与完整取消恢复策略仍未完成，参见 FU-004/FU-006。

当前采用进程固定策略，普通 Plugin 用法不变。设计、更新流程和宿主责任见[原生 DLL 热更新](../../docs/native-hot-update.md)。

## 启动、空配置与统一装配

启动顺序是宿主创建 `Runtime`，安装 `LoaderPlugin`，登记模块，最后载入配置树。以随宿主发布的 Greeting 为例，宿主取得 `PluginLoader` 后登记普通工厂：

```rust
loader.register_builtin("greeting@builtin", cordis_rs::loader::PluginModule::new(plugin))?;
let tree = loader.configuration().unwrap();
tree.load(0, profile_path).await?;
```

`plugin` 是宿主已链接的普通 `fn() -> Greeting`，`profile_path` 是配置文件路径。原 `Config` 可反序列化时用 `PluginModule::new`；配置含宿主拥有的 Rust 状态时，可用 `PluginModule::from_factory` 返回原 `PreparedPlugin` 的安装器。它不要求序列化任意 Arc，也不自动迁移插件私有状态。 宿主也可先调用 `PreparedPlugin::prepare`，在工厂中克隆准备结果；克隆不重新调用 `prepare`，共享原插件和输入。停止内置实例后，宿主应释放不再用于恢复的准备结果，避免模块目录继续保留数据库连接等业务资源。完整装配见 [unified_loader_host.rs](examples/unified_loader_host.rs)，非序列化状态用法见 [插件回归](tests/plugin.rs)。

没有业务插件的有效配置为：

```json
{"version":1,"root":[]}
```

此时 Loader、模块目录和配置树控制器可用，业务条目为空，不创建业务服务、监听端口或会话数据，也不加载原生 DLL。零字节文件不是有效配置。宿主随后可登记模块并调用 `tree.create`；无需重新创建 Runtime。注册模块本身不启动实例。

Loader 不决定进程是否常驻。Rust 宿主应等待退出信号或其他主服务；主函数返回后，后台异步任务不会阻止 Tokio 执行器结束。可运行的空配置宿主在 [empty_loader_host.rs](examples/empty_loader_host.rs)：

```powershell
cargo run --locked -p cordis-loader --example empty_loader_host -- D:/trusted-plugins/plugins.json
```

该示例等待 Enter 后退出；CI 可追加 `--check`，检查空树后立即清理退出。Runtime 的内建日志等基础设施仍由内核提供，不作为业务模块搬到 Loader 中。

## 从内置实现切换到新版模块

沿用上例，将审核通过、与当前宿主兼容的新产物登记为独立名称 `greeting@2`，然后保留条目 `id`，把其 `module` 改为 `greeting@2`。`tree.replace` 先解析和准备候选，再执行旧实例清理和新版安装；准备失败保留旧实例，安装失败沿用配置树的恢复报告。模块登记与配置修改分开，宿主可在校验后提交切换。

预链接模块名称不可被源码或 DLL 注册静默遮蔽，重复内置注册也会拒绝。源码/DLL 原有名称映射更新仍保留；用于受控发布时，建议使用不同版本名称，使配置和恢复目标明确。

服务消费者应在新请求中重新 `get` 当前服务。原有 `Arc` 和 `ServiceRef` 均绑定原提供者，不会自动跟随新版；状态交接、在途任务、更新通知和产物签名策略由宿主协调。统一装配不保证零停顿，Core/契约不兼容时仍拒绝原生加载；旧机器码保持固定。

真实验收将预链接 v1 换成 Builder 构建的 v2 DLL，并检查准备失败、安装失败恢复、旧引用失效和父级清理：

```powershell
python -B scripts/run_cordis_dev.py --package cordis-loader --example unified_loader_host --target-dir target/cordis-unified -- tmp/cordis-unified
```

这条验收不代表 Core 应用已迁移全部内置插件，也不包含远端下载或手机客户端接入。

## 镜像预算与宿主重启

静态链接后直接挂载的 `Plugin` 不占原生镜像名额。通过 Loader 加载的同一 DLL 路径可承载多个实例，仍只占一个名额；不同不可变版本路径分别计数。共享同一份 `cordis-loader` 注册表的 Loader 共用预算，实例停止不返还名额。

宿主可以在启动时或运行期间调整预算。例如，将默认的 512 提高到 1024：

```rust
cordis_loader::set_native_image_limit(1024)?;
let report = cordis_loader::native_image_diagnostics();
assert_eq!(report.image_limit, 1024);
```

上限必须为正数，不能低于当前已固定的数量；无效设置保持原预算。设置与固定记录提交共用注册表锁。达到上限后仍可复用已固定路径，新增路径返回包含已用数量和上限的错误，保留现有实例。预算限制固定记录数，不限制插件堆、静态缓存或依赖内存。

退出承载 Loader 的进程后，其映射释放，新的进程从默认预算和空注册表开始；重建逻辑 Runtime 或只重启客户端不重置注册表。磁盘产物仍需宿主清理。提高预算不会开启物理卸载，也不会让静态链接的实现自动获得新代码；需要代码热更新的插件应通过独立模块加载，状态交接和旧服务引用的替换由宿主协调。

`cargo test -p cordis-loader --lib --test image_limit` 验证 512/1024 条固定记录和并发最后一个名额；真实库验收入口为 `image_limit_host`：

```powershell
python -B scripts/run_cordis_dev.py --package cordis-loader --example image_limit_host --target-dir target/cordis-budget -- tmp/cordis-budget
```

该入口以小预算验证满额复用、拒绝新增时保留服务、拒绝无效下调和扩容后继续换版，结束后镜像保持固定；它不代表已经实装 1024 个 DLL 或测过该规模内存。

## 镜像诊断与失败阶段

宿主调用 `native_image_diagnostics()`，在同一注册表锁内取得当前预算和全部已固定路径的拥有快照。`policy` 为 `PinnedForProcess`；快照不枚举业务对象或提供回收许可。

例如，宿主记录剩余镜像预算：

```rust
let report = cordis_loader::native_image_diagnostics();
let remaining = report.image_limit - report.images.len();
```

`Error::stage` 区分 `Build`、`Open`、`Prepare`、`Install` 和 `Rollback`。其他错误保留 `Unspecified`。构建失败不能视为原插件工厂已被调用；准备失败保留旧实例，安装失败尝试重新准备并安装旧版本，回滚失败单独报告。回滚不撤销已发生的外部业务副作用。

`Error` 的结构体字面量需包含 `stage`，普通调用方可继续使用 `Error::new`。真实失败阶段回归与源码监听见 [native_plugin_host.rs](examples/native_plugin_host.rs)。物理回收实验及其独立接口已从当前方案撤除，历史审计和原型保留在 Git 历史中。
