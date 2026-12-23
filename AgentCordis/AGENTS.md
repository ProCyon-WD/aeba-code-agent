# CodeAgent-Cordis 代码规则

## 任务收尾与持久化内容清理

- 每项任务完成前都必须审查本任务及其涉及范围内的持久化内容是否仍需保留，包括仅修改规则或文档的任务。审查对象包括过期或重复的测试与夹具、临时脚本、测试输出、快照、报告、缓存、备份及被替代的文档。
- 对确认已无用途的内容执行清理；删除测试前确认相关行为已移除或仍有有效回归覆盖，删除备份和证据前确认已无恢复、验收或未关闭跟进项的需要。不得仅凭文件年龄、名称或未被 Git 跟踪就判定可删；用途不明或涉及其他未完成工作的内容保留并说明原因。
- 在任务完成说明中简要报告本次清理审查结果：删除了什么、仍需保留的候选项及原因；没有可删内容时也明确说明。清理后运行与受影响内容相称的检查。
- AST 清单、审计快照、运行证据及性能结果只写入忽略的 `tmp/`、`target/` 或 CI 制品；不作为文档生成的入库输入。

## Rust Cordis API 文档

- 公开 API 的统一阅读入口为 `docs/rust-cordis-api/index.html`，由源码 AST、既有逐 API 行为审查和 `scripts/cordis_api_audit/api_reference_content.py` 生成；不要手改 HTML 或另建平行接口清单。
- Rust 接口或行为变化时，按原有审查流程检查实现与回归，更新行为说明和受影响模块导读，然后运行 `python -B scripts/cordis_api_audit/build_api_reference.py` 及 `--check`。新增 API 必须有模块归属；TS 对应项只链接已确认的固定版本接口。
- 教程、生成的 API HTML、人工维护的说明与正常测试夹具保留在仓库。

## 依赖边界

- `crates/cordis-rs` 是唯一运行时实现，不得依赖任何 workspace crate 或宿主应用；`cordis-plugin-sdk` 只依赖 `cordis-rs`；`cordis-loader` 只依赖 `cordis-rs` 和示例 crate。
- `cordis-rs` 内部分层由 `python -B scripts/check_cordis_layers.py` 检查：核心层不得反向引用 `sdk`、`compat`、`timer`、`loader`。
- 宿主应用的接入方式由宿主仓库维护；本仓文档链接宿主代码时使用跨仓库的固定地址，不复制宿主源码。

## Rust 测试

- 测试用例和测试辅助文件统一放在各 crate 与 `src/` 同级的 `tests/`。`src/` 禁止放置 `tests.rs`、`tests/` 子目录、独立测试辅助文件及内联测试用例。
- 单元测试放在 `tests/unit/`，按源模块的相对路径组织。需要访问私有接口时，在所属源模块用 `#[cfg(test)]` 和 `#[path = "..."]` 声明入口。必须与生产类型定义同址的测试钩子也使用 `#[cfg(test)]`。
- 集成测试通过公开接口验证，入口位于 `tests/<snake_case>.rs`。共享辅助模块和夹具分别放在 `tests/support/`、`tests/fixtures/`。
- 使用 `python -B scripts/check_test_layout.py` 检查文件布局。
