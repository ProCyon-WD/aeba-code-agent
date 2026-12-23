# 初始快照与验证记录

## 来源

输入为三个源码压缩包。目录名去除 `-master` 后缀，保留各自的隐藏目录、原有许可证与锁文件。源包共 7,572 份文件，其中 7,569 份按原内容和执行位导入。唯一排除项是 Core 中 ACP 测试的三份配套 TLS 文件。以下提交标识读取自 ZIP 注释，未向上游独立核验。压缩包未提供上游完整 Git 历史。

| 压缩包 | ZIP 注释中的提交 | 文件数 | SHA-256 |
| --- | --- | ---: | --- |
| AgentCore-master.zip | `e6bcdebf449deb2c0c12d45abcbc41ad935fd96c` | 6,539 | `729ea463cb66fd9800edfb8898e23c925d59ddf0ed5fec459443f5a8346eb321` |
| AgentContracts-master.zip | `a287dffcf7194dcfd0ccc93f6679d024644018ac` | 667 | `330ed27e6abecb89c5730ae3e023c47bce04e64952f6d9d2bb77b935b2d7cad7` |
| AgentCordis-master.zip | `8fdf442b9303427c5d2662dae25fb8095c42a6de` | 366 | `84db339c00057529aa37521f3c4bd22f0bbae0fff445fe90e388be594d3d8100` |

三个源码目录在基线中的 Git 树对象分别为 `6424e03f872ef85bfdcc5933aa162c332bed98df`（Core）、`1512e2bab6b1f8099bc530beb38242290e881b02`（Contracts）和 `a349a090dce9816c57aa7aefa0b487076e9a1b9b`（Cordis）。可用 `git ls-tree HEAD AgentCore AgentContracts AgentCordis` 对照本次导入，后续开发修改会自然改变相应树对象。

## ACP 测试夹具

[ACP 集成测试](../AgentCore/apps/server/tests/integration/product_cli/acp_windows.rs) 从 `apps/server/tests/fixtures/acp-model/` 读取 `server-key.der`、`server.der` 和 `authority.pem`。为避免把固定私钥写进版本历史，三者都改为在本机通过[测试脚本](../tools/acp_fixture.py)生成。脚本只在生成时使用临时签发密钥，测试服务器私钥仅保留在被忽略的目录中。生产代码与测试逻辑均未修改。

## 依赖偏差

| 调用方 | 依赖 | 原锁文件提交前缀 | 压缩包提交前缀 |
| --- | --- | --- | --- |
| Core | Contracts 的 23 个包 | `a287dffc` | `a287dffc` |
| Core | cordis-rs | `a1355b60` | `8fdf442b` |
| Core | cordis-loader、cordis-plugin-sdk | `d1b921b9` | `8fdf442b` |
| Contracts 独立构建 | cordis-rs | `ed84beb1` | `8fdf442b` |

依据见 [Core 锁文件](../AgentCore/Cargo.lock) 与 [Contracts 锁文件](../AgentContracts/Cargo.lock)。构建 Core 时由 Core 的锁文件决定传递依赖解析。独立构建 Contracts 才使用其自身的锁文件。联调副本统一使用随附 Cordis 源码，有可能暴露 API 差异。先保留原始版本，再依据编译和测试结果决定是否升级。

[Core 清单](../AgentCore/Cargo.toml) 有 144 条显式成员记录，去重后 142 个目录。`cli-model-commands` 和 `cli-update-commands` 各列两次。另有 `permission` 和 `permission-approval` 由 [bootstrap-runtime](../AgentCore/crates/core/bootstrap-runtime/Cargo.toml) 通过路径依赖引入。显式列表长度不能用作 Cargo 实际解析的包数。Contracts 和 Cordis 各有 23 和 8 个显式成员。

## 已执行的检查

| 检查 | 结果 |
| --- | --- |
| ZIP 与 Git 索引逐文件比对 | 7,569 份内容与模式相符，含 15 个可执行文件。另 3 份测试夹具排除 |
| 随附 [ripgrep](../AgentCore/vendor/ripgrep/README.md) | 6 个平台二进制的 SHA-256 与随包清单相符，未运行这些二进制 |
| 常见密钥格式、私钥文件及本地配置筛查 | 文本扫描未识别二进制 DER 私钥。二进制复核后排除 ACP 固定私钥与两份证书。检查无法排除全部敏感信息 |
| ACP 测试夹具生成 | OpenSSL 验证测试 CA、服务端证书、回环 IP 和密钥配对，生成文件受忽略规则保护 |
| Core 与 Cordis 的 check_test_layout.py | 通过 |
| Cordis 的 check_cordis_layers.py | 通过 |
| Contracts 的 check_contracts_boundaries.py | 0 项发现。因未附设计仓，脚本跳过设计对照 |
| tools/workspace.py | 81 个插件包与目录匹配，27 处本地依赖对应正确，副本仅两份清单发生变化。拒绝已占用的构建名和越界路径 |

导入环境没有 Cargo、Rust 工具链与 protoc。Core 的插件边界检查依赖 `cargo metadata`，本次未能完成，也未运行 OpenAPI 与 SDK 生成、Rust 编译、端到端会话及模型调用。以上验证不代表 Rust 构建和运行时测试通过。
