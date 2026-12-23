# AEBA Code Agent

本仓按三个独立 Rust 工作区维护 CodeAgent 源码。开发后端功能先读 [AgentCore](AgentCore/README.md)，查跨插件接口看 [AgentContracts](AgentContracts/README.md)，查插件生命周期和服务装配看 [AgentCordis](AgentCordis/README.md)。三者共享 Git 历史，各自保留 Cargo 清单、锁文件与开发约定。根目录没有 Cargo 工作区。

[源码导览与审批接入分析](docs/architecture.md) · [快照来源与验证记录](docs/import.md) · [Core 开发指南](AgentCore/docs/developer-guide.md)

| 路径 | 维护内容 | 开发约定 |
| --- | --- | --- |
| [AgentCore](AgentCore/) | 后端进程、Rust SDK、模型与工具、会话、权限、子代理及团队 | [Core 约定](AgentCore/AGENTS.md) |
| [AgentContracts](AgentContracts/) | 公共执行协议、事件、服务接口、传输对象与 Schema | [契约约定](AgentContracts/AGENTS.md) |
| [AgentCordis](AgentCordis/) | Cordis 运行时、插件 SDK、加载器与示例 | [框架约定](AgentCordis/AGENTS.md) |

**范围。** 三个快照不含独立的 CodeAgentTUI 和设计仓。默认运行路径为 v2。本分支包含默认关闭的 [AEBA 个性化审批插件](docs/aeba.md)，通过本地命令管理，未改 TUI。上游工作流保留在各子目录的 `.github/`，不会自动成为本仓根级工作流。

## 先检查三个工作区

在仓库根目录使用 Python 3.11+ 执行以下命令。它检查显式成员、插件目录、跨工作区依赖的包名和版本，不下载第三方依赖。原始清单的两处重复成员会显示提示，详见[快照记录](docs/import.md)。

```sh
python3 -B tools/workspace.py
```

## ACP 测试证书

原包中 ACP 回环 HTTPS 测试使用一把固定私钥。仓库排除了这把私钥及其配套证书，在首次编译含 ACP 的测试前用 [acp_fixture.py](tools/acp_fixture.py) 本地生成。下方两组命令都包含这一步。该脚本要求 OpenSSL 3，生成的密钥和证书均由 Git 忽略，只用于本机测试。证书有效期为 30 天。已有文件不会被覆盖，后续构建可以跳过此步。到期后先移走原来的测试夹具目录 `AgentCore/apps/server/tests/fixtures/acp-model/`，再重新生成。

## 使用随附源码联调

**先选构建方式。** Core 原始配置仍按 GitCode SSH 地址解析依赖。随附的 Contracts 对应原锁定提交，Cordis 与原锁定提交不同。无上游仓库访问权限或要联调本地改动时，使用下面的构建副本。验收上游版本时使用后文的原锁路径。

准备 Git、Python 3.11+、Rust stable（Cordis 声明最低 1.100，含 rustfmt 与 clippy）、protoc、OpenSSL 3 命令行工具和本机编译工具链。第三方 Rust 包仍需要镜像访问能力或已有缓存。以下为 Bash 示例。

```sh
# 在仓库根目录生成一个新的构建副本
python3 -B tools/workspace.py --prepare dev01
cd .local-build/dev01/AgentCore
python3 -B ../../../tools/acp_fixture.py

# 只允许副本更新依赖解析，先生成后续 --locked 会使用的本地锁
cargo metadata --format-version 1 > /dev/null
python3 -B scripts/export_openapi.py
python3 -B scripts/generate_rust_sdk.py --from-source
cargo check --workspace --all-targets --locked
cargo run --locked -p codeagent-core --bin codeagent -- --help
```

[联调脚本](tools/workspace.py) 复制三个工作区内已被 Git 跟踪的文件，读取工作树当前内容，包括尚未提交的修改。新增文件先用 `git add` 纳入索引。生成目录不会覆盖同名副本，也不会与源码双向同步。请在三个原目录修改源码，再用新的构建名生成副本。仅在确认没有需要保留的改动后清理旧副本。

脚本只在副本中改写两个根清单里的依赖来源。Core 对 Contracts 的 23 处依赖、对 Cordis 的 3 处依赖以及 Contracts 对 Cordis 的 1 处依赖都指向相邻目录。脚本保留 Cargo 别名与特性。包版本相符仍需编译和回归验证。

## 按上游锁文件验收

在三个原目录分别运行命令，需要原依赖仓库的 SSH 读取权限。Core 使用原始 Git 来源时才适合运行上游架构门禁。联调副本的跨工作区路径与上游要求有差异。

```sh
(cd AgentContracts && python3 -B scripts/check_contracts_boundaries.py)
(cd AgentCordis && python3 -B scripts/check_cordis_layers.py && python3 -B scripts/check_test_layout.py)
cd AgentCore
python3 -B ../tools/acp_fixture.py
python3 -B scripts/check_test_layout.py
python3 -B scripts/check_plugin_boundaries.py
cargo fetch --locked
python3 -B scripts/export_openapi.py
python3 -B scripts/generate_rust_sdk.py --from-source
cargo check --workspace --all-targets --locked
```

Core 的 OpenAPI 和 SDK 生成目录受忽略规则管理。服务启动、模型配置和访问令牌说明见 [Core 运行说明](AgentCore/README.md)。请勿提交运行数据、个人环境变量、模型凭据或会话记录。
