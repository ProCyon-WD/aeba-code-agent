# CodeAgent-Cordis

Rust 实现的 Cordis 插件框架，从 CodeAgent 中抽出的独立工程：负责插件启动和停止、服务依赖、事件通知、后台任务、资源清理，以及把普通 Rust library 插件编译并挂入运行中的进程。框架本身不包含任何宿主业务；宿主应用以依赖方式引入 `cordis-rs` 和 `cordis-plugin-sdk`。

插件升级见 [面向插件作者的 changelog](CHANGELOG.md)。

公开契约以 TS Cordis 为对照，统一阅读入口为 [Rust Cordis API 参考](docs/rust-cordis-api/index.html)；入门见 [插件指南](docs/cordis-plugin-guide.md) 和 [教程](docs/rust-cordis-tutorial.md)。

## 目录

```text
crates/
  cordis-rs/              唯一运行时实现：Context、Fiber、Service、Event、Effect、Loader
  cordis-plugin-sdk/      插件开发门面，重导出 cordis-rs 的全部公开类型
  cordis-build/           静态装配依赖检查与 InjectSpec 生成
  cordis-loader/          把普通 Rust library 插件编译并挂入运行中的进程（HMR）
  cordis-wire/            规划说明；当前无独立 Cordis 线协议
  cordis-plugin-macros/   规划说明；当前无可抽取宏实现
examples/plugins/         可编译示例，参与 workspace 构建与 CI
docs/                     指南、教程、生成的 API 参考与工程跟进
scripts/                  分层与测试布局门禁、API 文档生成链路、固定 TS 对照
```

## 依赖边界

- `cordis-rs` 不得依赖任何 workspace crate 或宿主应用；`cordis-plugin-sdk` 只依赖 `cordis-rs`；`cordis-loader` 只依赖 `cordis-rs` 和示例。
- `crates/cordis-rs` 内部的分层方向由 `python -B scripts/check_cordis_layers.py` 检查：核心层不得反向引用 `sdk`、`loader`、`timer`。
- 依赖方向是单向的：宿主依赖 Cordis，Cordis 不依赖宿主。

## 宿主如何管理日志订阅

临时接收日志时，使用 `let _guard = service.scoped_exporter(options, callback);`，将句柄保留到接收结束。丢弃句柄或调用 `unsubscribe()` 会阻止新回调进入，已获准执行的回调可以完成。

使用 `LoggerService::exporter` 创建的长期订阅在丢弃句柄后仍然有效。需要提前结束时保留句柄，显式调用 `unsubscribe()`。插件内使用 `ctx.log_exporter`，插件退出时框架自动退订并等待在途回调完成。

## 构建与检查

统一回归入口为 `python -B scripts/run_cordis_ci.py`。`--suite native` 执行 Rust、Python、文档和真实插件热加载检查；`--suite ts` 安装锁定的 npm 依赖并对照 TS Cordis 4.0.5。同一工作区的 TS 安装和对照共用跨进程锁，后一次运行等待前一次对照结束，避免 `npm ci` 删除在用依赖；不同工作区可并行执行。需要 Rust stable（至少 1.100）、Python 3.11+；TS 对照另需 Node.js 24 和 npm。任一检查失败都会返回非零退出码，当前尝试的日志和结果保存在忽略的 `tmp/cordis-ci/<运行时间>/`。

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --locked --workspace --all-features
cargo test --locked -p cordis-rs --no-default-features
cargo run --locked -p cordis-rs --example cordis_tutorial -- all
python -B scripts/check_cordis_layers.py
python -B scripts/check_test_layout.py
python -B -m unittest discover -s scripts/tests -p 'test_cordis_*.py'
python -B scripts/cordis_api_audit/build_api_reference.py --check
```

## 持续集成

GitCode 的 Jenkins 配置入口为 [.ci/ci.yml](.ci/ci.yml)。PR、`master` 推送和手动构建共用 `rust-builder`，依次执行原生回归和固定 TS 对照。两台 Linux x86_64 执行机提供 Rust 工具链和 Python。仓库在 TS 步骤下载带 npm 的固定版本 Node.js 24，校验 SHA-256，将安装包缓存到本仓的 `target/cordis-ci-tools/`。缓存随执行机上的 Cargo 缓存轮换。任一步失败会使构建失败，逐项日志、摘要和对照结果从本次运行目录归档。[.ci/build.sh](.ci/build.sh) 供仍使用 Shell 入口的调用方使用。

合入门禁的必跑步骤和通过判定由受信任的 Jenkins 配置维护，检查脚本固定到已批准的目标分支版本或单独管理的 CI 配置版本。服务在隔离工作区检出 PR 的精确源提交并预合并目标分支，再以该受信任版本定义的步骤检查待测代码。PR 可以修改 `.ci/build.sh`、执行器和工作流，因此 PR 版本脚本的零退出码只能作为辅助结果，不能独立证明必跑检查已执行；待测代码也不得覆盖受信任的门禁配置或其最终结果。

CI 服务维护者须接入 `rit-cac/CodeAgent-Cordis` 的 PR Webhook，配置仓库准入、鉴权、检出凭据和上述受信任门禁；仓库内的脚本不会自动建立服务端接入。创建、重新打开和更新 PR 时，将必跑步骤的逐项结果、日志及门禁配置版本关联回该源提交。缺少结果、检查失败或运行未完成时不得报告成功，源提交变化后重新检查。

首次接入先验证正常 PR 的全套检查通过。例如，验收门禁时在临时 PR 中加入必然失败的测试，同时将 PR 内的 `.ci/build.sh` 和执行器改为直接返回成功，确认 Jenkins 仍执行受信任的必跑步骤并拒绝合入；缺少任一步结果也必须拒绝。验收后清理临时改动与分支，再将当前提交的受信任 CI 成功状态设为合入条件。GitHub 的 [工作流](.github/workflows/ci.yml) 复用仓库内回归入口，额外在 Windows 上运行原生检查。

新增和修复的行为放入 Cargo 自动发现的测试套件，新增 Python 检查使用 `scripts/tests/test_*.py`。原生回归分别执行 `cordis-rs --no-default-features` 和整个 workspace 的 `--all-features`，包含 doc tests、编译契约夹具、Loom 测试、Loader 和 SDK；[静态依赖检查](docs/cordis-static-dependencies.md) 同时验证 CLI 预检查与 Cargo 构建门禁；示例验证插件替换与失败回退。通过结果只证明这些测试覆盖的场景，新增行为仍需补充相应回归。

本地回归默认写入 `tmp/cordis-ci/`。Jenkins 使用每次构建都会清空的 `tmp/ci/`，归档原生和 TS 两个套件的诊断。生成的 AST、临时插件源码和构建缓存留在工作区。自托管 Runner 应在归档后清理该次工作区，尚未验收或仍需排障的证据保留到跟进项关闭。

真实编译、源码替换和失败回退的验证入口：

```text
python -B scripts/run_cordis_dev.py --package cordis-loader --example native_plugin_host --target-dir target/cordis-native -- tmp/cordis-native-check
```

## 宿主如何引入

宿主以 git 依赖引入并固定到发布标签。以 CodeAgent 为例，宿主根 `Cargo.toml` 的写法：

```toml
[workspace.dependencies]
cordis-rs = { git = "ssh://git@gitcode.com/rit-cac/CodeAgent-Cordis.git", tag = "v0.3.0" }
cordis-plugin-sdk = { git = "ssh://git@gitcode.com/rit-cac/CodeAgent-Cordis.git", tag = "v0.3.0" }
```

各 crate 写 `workspace = true`。`Cargo.lock` 记录标签解析到的提交，`--locked` 在任何对该仓库有读权限的机器上都成立；开发者和 CI 需要能通过 SSH 读取本仓库。标签名与 `cordis-rs` 的版本号一致，`v0.3.0` 对应 `cordis-rs 0.3.0`；同一标签还包含 `cordis-plugin-sdk 0.2.0`、`cordis-loader 0.2.0` 和首次发布的 `cordis-build 0.1.0`。

本地联调时，在宿主根 `Cargo.toml` 用 `[patch."ssh://git@gitcode.com/rit-cac/CodeAgent-Cordis.git"]` 指向本地检出，不要改动依赖声明本身；这类补丁只用于本机，不提交。
