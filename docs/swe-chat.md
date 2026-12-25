# 用 SWE-chat 评估 CodeAgent AEBA

> **当前推荐**　要测双轨迹、Auto 打标、LLM 自动学习和候选立即激活，请从 [SWE-chat v2 会话级实验指南](swe-chat-v2.md) 开始。本文保留早期的无模型对照。

先回答一个具体问题。**如果用户已经审阅并激活了过去的编辑授权，接下来的编辑中，CodeAgent 还会打断用户多少次？** 下面提供两段可以从本文直接提取的代码，默认用 `learner local` 跑无模型对照，无需重做 SWE-chat 里的开发任务。**这组对照无法测量 LLM 离线学习的质量和成本。** 开启模型学习后会产生额外 Token，适配见第 6 节。

适用分支为 `feat/aeba-approval`。建议在干净的该分支检出目录操作，使用同一提交的指南和源码。第 4 节提供无需下载数据集的合成自检。本文没有 SWE-chat 实验结果。

| 要回答的问题 | 从哪里开始 | 实际测到什么 |
| --- | --- | --- |
| 数据里有多少可重复的授权目标？ | 第 1、2 节，只需 Python | 历史路径重复率，先判断是否值得编译 |
| AEBA 开启后减少了几次询问？ | 第 3、4 节，先跑 4 次合成编辑，再跑 10 组 | 真实权限插件及文件工具，在模拟用户选择下的成对差值 |
| 能否跨会话复用，能省多少真实审批 Token？ | 第 5、6 节 | 跨会话目标复用的估计，以及验证真实收益还需补的数据 |

## 1. 准备数据和隔离目录

选 [SALT-NLP/SWE-chat v2](https://huggingface.co/datasets/SALT-NLP/SWE-chat/tree/df393df57195593d4227aefc31f691f01d4b81a5)，先在 [Hugging Face 数据集页](https://huggingface.co/datasets/SALT-NLP/SWE-chat) 申请访问并接受条件。按照 [官方 CLI 用法](https://huggingface.co/docs/huggingface_hub/en/guides/cli) 登录有权限的账号。只下载 `conversations.parquet`（约 6.42 GB）和 `sessions.parquet`（约 36.6 MB）。预留下载、DuckDB 临时文件及可选 Rust 构建空间。已有相同版本的表可直接指定 `DATA`，跳过登录和下载。

从本仓顶层开始，后续 Bash 命令在同一个终端里完成。用 Python 3.11 或 3.12。所有数据和输出留在仓库外，不上传原始轨迹、个人标识、路径映射或凭据。

```bash
set -euo pipefail
umask 077
export ROOT="$(git rev-parse --show-toplevel)"
export DOC="$ROOT/docs/swe-chat.md"
export LAB="$(mktemp -d "$HOME/aeba-swechat.XXXXXXXX")"
export DATA="$LAB/data"
mkdir -p "$DATA" "$LAB/tmp"
export TMPDIR="$(cd "$LAB/tmp" && pwd -P)"
echo "LAB=$LAB"
git -C "$ROOT" rev-parse HEAD > "$LAB/code.rev"
cd "$LAB"
python3 -m venv .venv
source .venv/bin/activate
python -m pip install 'duckdb==1.4.3' 'huggingface_hub>=1,<2'
python -m pip freeze > packages.txt
REV=df393df57195593d4227aefc31f691f01d4b81a5
echo "$REV" > data.rev
hf auth login
hf download SALT-NLP/SWE-chat sessions.parquet conversations.parquet \
  --repo-type dataset --revision "$REV" --local-dir "$DATA"
```

[官方字段定义](https://huggingface.co/datasets/SALT-NLP/SWE-chat/blob/df393df57195593d4227aefc31f691f01d4b81a5/README.md) 中，两张表的发布切分都叫 `train`。实验要自己划分历史和留出段。请特别注意以下对应关系。

| 数据字段 | 适配方式 |
| --- | --- |
| `sessions.session_id`、`agent` | 按会话关联主轨迹，首轮限 Claude Code，排除仅有压缩增量的会话。无需合并子代理表 |
| `turn_type='tool_use'`、`turn_number`、`turn_id` | 按会话内全量工具调用排序。`is_conversational` 会滤掉工具调用，不能用来抽取动作 |
| `tool_call_id` | 同会话内缺失或重复的 ID 不作编辑样本。若后续关联 `tool_result`，也要按会话和调用 ID 唯一配对 |
| `tool_name='Edit'`、`file_path` | 只取目标路径，区分大小写。路径缺失时先剔除。扩展解析可检查 `tool_input_json.file_path` 并记录冲突 |
| `user_id`、`repo_id` | 跨会话分组时用作提交作者和仓库的代理标识。提交作者可能与操作者不同 |
| `strategy`、`prompt_pushback`、`tool_result`、提交记录 | 分别是 Entire 的记录策略、对用户文本的标注、工具结果及版本历史。都不能充当用户逐次审批的真值 |

**这个区分决定了实验能得出什么结论。** 数据没有统一的 CodeAgent 人工批准、明确拒绝、原生规则命中或审批模型费用字段。当前 [AEBA](aeba.md) 从可关联的明确批准生成候选，还要显式激活。单独把对话或 Parquet 交给 `codeagent-aeba learn` 无法导入历史。下面将历史编辑视为待评估的请求，用合成回复测试不同激活策略。

## 2. 先算历史复用潜力

直接执行下方命令即可从附录提取代码，无须另建仓库或粘贴附录。脚本按列扫描两张表，`--limit` 控制输出给 Rust 的组数，**不会**减少首次下载或 SQL 扫描量。

```bash
cd "$LAB"
awk '/^```python$/{p=1;next} /^```$/{p=0} p' "$DOC" > prepare.py
awk '/^```rust$/{p=1;next} /^```$/{p=0} p' "$DOC" > replay.rs
test -s prepare.py && test -s replay.rs
python prepare.py --limit 10 --out cases.json | tee profile.txt
```

默认一组对应一个历史会话。按全部工具调用的位置，前 60% 向下取整作为历史，余下作为留出段。只有历史段能产生激活依据。按组标识的稳定散列取样，保留历史中没有有效 Edit 的冷启动组。先检查以下输出。

- `agents` 用于确认当前快照里的代理名称。`funnel` 显示过滤后的会话、全部工具、原始 Edit、无效 ID、路径过滤、保留 Edit 和无测试 Edit 的组数。未出现的计数项为零。
- `E` 是选中组留出段的可回放 Edit 数，`T` 是这些组同一段内的全部工具调用数。`repeat` 统计目标在历史段至少出现 `k` 次的留出 Edit 次数。只统计历史，留出段中连续修改某个新文件不会自行达标。
- 同时看 `repeat/E` 与 `repeat/T`。后者仅覆盖有可回放测试 Edit 的选中组。若要统计所有可切分组，用 `--limit 0` 重跑，分母用 `funnel.all_held_tools`，包括没有可用测试 Edit 的组。分子仍只覆盖本方案的 Edit。
- `cases.json` 每组为 `[历史编辑数, 按时间排序的目标编号数组, 留出段工具总数]`。同组同路径用同一编号，编号不能跨组复用。文件里没有提示词、源码、原始路径或身份。

默认只比较会话内路径字符串，假设该会话工作目录稳定。绝对路径和相对路径分开，点路径、明显敏感名称、控制字符和不明确拼写保守剔除。编号会映射成临时文件，原始文件是否存在、是否链接、是否在工作区内均无法靠该编号证明。这个指标反映目标重复程度，不能直接解释成实际豁免率。

## 3. 接入真实权限链

### 构建现有测试

按 [仓库构建说明](../README.md) 准备 Rust stable 1.100 或更新版本、protoc、OpenSSL 3、Git 和编译工具。使用随仓库提供的 AgentContracts、AgentCordis。下面只改新建的构建副本，源码目录、生产配置和 `~/.cac` 均不变。

```bash
cd "$ROOT"
BUILD="swechat-$(basename "$LAB")"
BUILD="$(printf '%s' "$BUILD" | tr . -)"
python3 -B tools/workspace.py --prepare "$BUILD"
export CORE="$ROOT/.local-build/$BUILD/AgentCore"
cd "$CORE"
python3 -B ../../../tools/acp_fixture.py
cargo metadata --format-version 1 > /dev/null
python3 -B scripts/export_openapi.py
python3 -B scripts/generate_rust_sdk.py --from-source
rustc --version > "$LAB/rust-version.txt"
cp Cargo.lock "$LAB/Cargo.lock"
cargo test --locked -p codeagent-plugin-aeba
cargo test --locked -p codeagent-plugin-permission-approval \
  --test tool_permission_approval_chain -- aeba_ --test-threads=1
```

### 在副本里加一个测试入口

复用 [集成测试](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission-approval/tests/tool_permission_approval_chain.rs) 中的辅助函数和 [Chain](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission-approval/tests/support/tool_chain.rs)。现有 `learn_candidate` 写死了 `notes.txt`，所以附录自行等待证据落库、调用 `learn` 并遍历 `review`。不直接写 SQLite。代码依赖当前 `stats` 和 `review` 的文本格式，升级分支后要重新核对。

**如果追加过旧版附录 B**，先用第 2 节的 Rust 提取命令更新 `$LAB/replay.rs`。在构建副本的 `$TEST` 中只删除旧的 `swechat_edit` 函数及其紧邻的 `#[tokio::test]` 属性，再执行下方命令。也可用新的 `LAB` 重建副本。旧版仅凭函数名跳过追加，更新 Markdown 后仍会运行旧代码。下方的 `cmp` 若报告差异，请核对提取文件和已追加的测试。

```bash
cd "$CORE"
TEST=crates/core/plugins/agent-permissions-and-security/permission-approval/tests/tool_permission_approval_chain.rs
test -s "$LAB/replay.rs"
awk '/^```rust$/{p=1;next} /^```$/{p=0} p' "$DOC" | cmp - "$LAB/replay.rs"
if grep -q '^async fn swechat_edit()' "$TEST"; then
  # 已追加时核对整个测试，防止沿用旧版。
  tail -n "$(awk 'END {print NR}' "$LAB/replay.rs")" "$TEST" | cmp - "$LAB/replay.rs"
else
  printf '\n' >> "$TEST"
  cat "$LAB/replay.rs" >> "$TEST"
fi
cargo test --locked -p codeagent-plugin-permission-approval \
  --test tool_permission_approval_chain --no-run
```

每组分别挂载两次真实的交互式主代理测试环境，数据目录和工作区相互隔离。两臂输入编号、合成内容和顺序完全一致，每个 Edit 前先 Read，检查执行结果和写入内容。准备性 Read 不计入询问数、分类次数或原始工具总数。全程不运行数据集里的 Shell、脚本或模型输出。

| 环节 | A 组，AEBA off | B 组，AEBA on |
| --- | --- | --- |
| 历史段 | default 模式，每次询问回复 Once | 相同回复，等待每条历史证据落库 |
| 切分点 | 无操作 | `learn → review → activate`，仅激活支持数达到 `k` 的候选。`k=0` 专门表示不激活 |
| 留出段 | 统计真实询问与分类器进入次数 | 同口径计数，未命中仍回 Once。保持自动学习关闭，留出段不再学习或激活 |

这里的 Once 和批量激活是隔离实验的假设。生产中仍需用户审阅。选择 Once 能避免原生 Always 记忆授权影响对照。原生规则仍优先，AEBA 只在原生规则未命中时提供放行票，其他 Hook 仍可要求审批。

## 4. 怎么跑和怎么看结果

以下函数在同一个 Bash 终端里定义一次。参数依次是样本文件、测试模式、激活门槛和日志文件名。第五个参数 `smoke` 仅用于下方合成自检。每组必须有且只有一对结果，任一执行或配对失败都会中断。

```bash
run_swechat() {
  export CASES="$LAB/$1" EVAL_MODE="$2" MIN_SUPPORT="$3"
  local log="$LAB/$4.log"
  (cd "$CORE" && cargo test --locked -p codeagent-plugin-permission-approval \
     --test tool_permission_approval_chain -- swechat_edit --exact --nocapture --test-threads=1) \
     2>&1 | tee "$log"
  python - "$CASES" "$log" "$EVAL_MODE" "$MIN_SUPPORT" "${5:-}" <<'PY'
import json, sys
path, log, mode, k, check = sys.argv[1:]
cases = json.load(open(path))
arms = {False:{}, True:{}}
for line in open(log):
    if "SWECHAT {" not in line:
        continue
    row = json.loads(line.split("SWECHAT ",1)[1])
    side, i = arms[row["on"]], row["group"]
    assert row["mode"] == mode and row["k"] == int(k) and i not in side
    n, ids, t = cases[i]
    assert (row["train"],row["E"],row["T"]) == (n,len(ids)-n,t)
    side[i] = row
for side in arms.values():
    assert set(side) == set(range(len(cases))), "missing pairs"
def total(on, col):
    return sum(r[col] for r in arms[on].values())
E, T = total(False,"E"), total(False,"T")
if check == "smoke":
    assert len(cases) == 1 and (E, T) == (2, 2) and k in ("0", "2")
    for on in arms:
        active = int(on and k == "2")
        asks = 2 - active
        expected = (active, asks, 2 * asks if mode == "auto" else 0)
        actual = tuple(total(on, col) for col in ("activated", "asks", "classifier_calls"))
        assert actual == expected, (path, mode, k, on, actual, expected)
print("groups",len(cases),"E",E,"T",T,"activated",total(True,"activated"))
for col in ("asks","classifier_calls"):
    a,b = total(False,col),total(True,col)
    print(col,"off",a,"on",b,"delta",a-b,"relative",(a-b)/a if a else "NA",
          "delta_per_edit",(a-b)/E,"delta_per_selected_tool",(a-b)/T)
PY
}
```

**先用两组合成样本自检。** 每组历史都编辑两次 A。单会话留出段编辑 A、B，跨会话样例在下一会话编辑 B、A。这里直接给出第 5 节按仓库根目录归一化后的编号，检查两类输入的回放与配对。自检不涉及原始路径提取或真实的会话切换。

```bash
printf '%s\n' '[[2,[0,0,0,1],2]]' > "$LAB/smoke-within.json"
printf '%s\n' '[[2,[0,0,1,0],2]]' > "$LAB/smoke-cross.json"
for split in within cross; do
  for mode in default auto; do
    for k in 0 2; do
      run_swechat "smoke-$split.json" "$mode" "$k" "smoke-$split-$mode-$k" smoke
    done
  done
done
```

两种输入都应得到 `E=2`、`T=2`，仅在 AEBA 开启且 `k=2` 时激活 A。下表列出自检断言的预期计数，顺序为 AEBA 关闭 / 开启。数字仅用于验证夹具。

| 模式 | k | Edit 询问数 | Edit 分类次数 |
| --- | --- | --- | --- |
| default | 0 | 2 / 2 | 0 / 0 |
| default | 2 | 2 / 1 | 0 / 0 |
| auto | 0 | 2 / 2 | 4 / 4 |
| auto | 2 | 2 / 1 | 4 / 2 |

**再跑同一批 10 组。** 先固定 `k=2` 作为主结果，`k=0` 检查是否存在额外干预，`k=1,3` 看敏感性。不要根据留出表现重新挑门槛。要扩量，可用 `python prepare.py --limit 100 --out cases100.json` 在 `$LAB` 重新生成样本，然后替换下面的文件名。

```bash
for k in 0 1 2 3; do
  run_swechat cases.json default "$k" "within-default-$k"
done
run_swechat cases.json auto 2 within-auto-2
```

**auto 在这里是受控对照。** 仅在合成工作区，`CountAsk` 对准备性 Read 返回 Allow，只对 Edit 计数并返回 Ask，未接入真实 LLM。回复后的复核可能再次分类，所以询问数和分类次数分别统计。default 里分类器调用通常为零。两组初次匹配的命中数也不等于最终省下的询问数。

| 输出 | 统计口径 |
| --- | --- |
| `asks` | 留出段 Edit 实际进入待审批队列的次数。A、B 分别记作 `Aq`、`Bq` |
| `classifier_calls` | 留出段 Edit 调用分类器的总次数，包含复核，记作 `Ac`、`Bc` |
| `relative` | 询问减少率 `(Aq−Bq)/Aq` 或分类调用减少率 `(Ac−Bc)/Ac`，分母为 0 时显示 NA |
| `delta_per_edit` | 对应差值除以 `E`。分类器对每次 Edit 可能进入多次，此值可以超过 1 |
| `delta_per_selected_tool` | 对应差值除以 `T`。可用于衡量 Edit 优化对所选流量的贡献，其他工具没有进入 Rust 回放 |
| `activated` | B 组历史段实际激活的规则总数，可结合少问次数估计每条规则带来的收益 |

汇总脚本先加总计数再做除法。正式报告建议并列给出组数、过滤量、冷启动组数（`cases.json` 中第一项为 0 的组数）、`E`、`T`、两臂原始计数和门槛。不确定性可对成对的组做 bootstrap，同一组的 A、B 一起重采样。仅跑 10 组时视为试跑。保留负差值和失败组，排查原因后按原样本重跑，不要只汇总命中的组。

## 5. 跨会话和其他工具怎么适配

**跨会话更接近长期授权。** 仅在能核实仓库根目录、操作者代理和相对路径基准时启用。`roots.json` 是实验者在本地准备的映射，键是实际 `session_id`，值是历史会话里的 POSIX 仓库根。需核实会话工作目录在整个会话中等于该根。可参照原始轨迹里的 `cwd`（若存在）和检出信息核对，不能从文件路径公共前缀或仓库名推断。以下仅是格式示例。

```json
{
  "session-id-1": "/home/alice/work/repo",
  "session-id-2": "/mnt/checkouts/repo"
}
```

```bash
cd "$LAB"
# 先将核验好的映射保存为 $LAB/roots.json
python prepare.py --roots roots.json --limit 10 --out cross.json | tee cross-profile.txt
run_swechat cross.json default 2 cross-default-2
run_swechat cross.json auto 2 cross-auto-2
```

同一 `(user_id, repo_id)` 归为一组，按首个工具时间排序，取前 60% 的完整会话作历史，至少一条。要求所有工具都有时间且最后一条历史工具早于第一条测试工具。丢弃不能切分或时间交叠的组。所有历史会话一起学习，所有留出会话冻结规则。只在根路径边界内去掉绝对前缀，相对路径按已验证的根解释。

适配器将不同检出映射到同一逻辑工作区。每组每臂共用同一个测试 Chain，测试夹具内部的会话 ID 固定为 `s`。这一版能测跨历史会话的目标复用潜力，不能证明真实切换会话或物理目录后仍然命中。生产 [匹配器](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/matcher.rs) 还绑定宿主数据目录、主代理角色、工作区 ID、物理工作目录、目标和操作。要验证会话切换，需要让夹具逐会话生成新的身份与会话 ID，同时保持同一授权范围的物理根和数据目录不变。

**扩展到 Write。** 首轮只做 Edit，避免把其他客户端的 Write 误判为新建。下一步将 `(操作, 相对目标)` 作为规则键，文件状态仍按目标共享。保留两个阶段同样的状态构造和校验。

| 动作 | 需要核实的前置状态 | 回放输入 |
| --- | --- | --- |
| `Edit` | 目标为已有普通文件 | 准备合成文件，先 Read，再用唯一旧值和新值编辑 |
| `Write/create` | 有调用前快照证明文件不存在，父目录存在 | 准备父目录，传合成内容，`overwrite=false` |
| `Write/overwrite` | 有调用前快照证明文件已存在 | 先 Read，传合成内容和 `overwrite=true` |
| 状态缺失、Shell、补丁、第三方工具或子代理 | 当前证据不足或超出插件边界 | 单独统计，不拆成若干个 Edit，不用最终提交反推初始状态 |

## 6. 如果要测真实收益

- **用户偏好与风险**。在独立抽样中让评审者只看当时可见的上下文、工具参数和文件信息，分别标注一次性批准、是否愿长期授权、拒绝和无法判断。用历史段的批准及授权选择训练，用留出段标签测误放。分别报告“明确拒绝中被放行的比例”和“放行中被明确拒绝的比例”，未标注单列。不要把固定 Once 试验用作安全性结论。
- **真实模型开销**。另建有预算上限的 auto 对照，将 `CountAsk` 替换为实际审批分类器，在审批请求边界单独记录调用 ID、复核、重试、缓存、输入输出 Token 和延迟。按相同模型、提示词、历史与工具状态配对。净节省 Token = A 组审批用量 − B 组审批用量 − B 组学习用量，三项分别列出。SWE-chat 的主代理 Token 和模拟分类次数不足以推算这个数。接入外部模型前需核对数据使用条件并做脱敏。
- **反例**。另用受控夹具验证显式 Reject、撤销、原生 Deny、错误工作区及敏感目标。可复用 [项目回归测试](aeba.md#回归测试)。本试验把路径转成编号，不能评估这些安全边界，也不能评估原始开发任务的完成率。

### 增加 LLM 自动学习实验组

附录 B 预设本地同步学习，使用合成文件名和模拟审批。增加实验组时参考 [AEBA 离线学习](aeba.md#启用-llm-离线学习)，单独使用全新的数据目录。

1. 在回放宿主挂载真实 `ModelSelector` 和 `LlmRuntimeService`，保持审批模式和审批标签与对照一致。只使用计数分类器的环境无法执行学习推理。先用本地模拟服务跑通请求及统计，再接有预算限制的模型。
2. 在历史段开始前通过 `manage` 依次执行 `on`、`learner llm`、`learn-interval 10`、`auto-learn on`。这里的 10 指待学习的批准条数。自动调度有 60 秒保底，快速离线回放应记录实际批次和批量，避免把现实时间和轨迹时间混为一谈。
3. 需要测用户意图时，要让脱敏后的用户原文经真实 prompt 入口进入同一次 session 和 run，确保文中的相对路径与映射后的目标一致。保留授权条件。附录直接调用工具的方式没有这段上下文，只能测重复批准推断。原始工具执行成功不等于用户明确批准。
4. 在切分处等历史审批全部落库，执行 `learn` 补齐尾批。设置超时并轮询 `learn-status`。若 `blocked>0`，说明超限样本已隔离待处理，仍计入 `pending`。即使队列为空，也要记录该组为学习未完成，处理后手动执行 `learn` 重试。确认 `pending=0`、`queued=0`、`running=false`、`blocked=0` 并检查错误后，才关闭自动学习，审阅并按同一实验策略激活候选，冻结规则后回放留出段。按会话或用户与工作区组合隔离目录，禁止使用留出段证据训练。
5. 分别记录 `source=explicit` 和 `source=inferred` 候选数、激活数、后续命中与误放。取 `learn-status` 的 `input_tokens` 和 `output_tokens` 前后差值之和作为学习用量，缓存输入不重复相加。按 `unreported` 差值标出用量不完整的组，超时和重试另列，必要时对照提供方账单。只有实际调用审批模型的实验才能报告真实审批 Token 节省。

### 常见问题

| 现象 | 优先排查 |
| --- | --- |
| Hugging Face 返回 401/403 | 在网页确认已获访问权，检查 `hf auth whoami` 是否同一账号。不要把 Token 写进脚本 |
| 输出组数为 0 | 核对 `agents`、`Edit` 大小写、`file_path` 和 `tool_call_id`。跨会话时检查根目录、作者和时间是否齐全 |
| Cargo 要求 GitCode SSH 或找不到 SDK | 确认在 `$CORE` 构建副本里运行，已生成本地锁和 SDK |
| 编译通过却显示 0 tests | 检查追加位置、精确测试名和执行目录。汇总脚本会拒绝缺失的配对 |
| auto 报 `Read stopped and waited for a reply` | 按第 3 节替换旧版夹具。留出段会先执行 Read，旧分类器对它返回 Ask，回放循环只处理 Edit 的询问 |
| `training evidence missing`、`k=0` 也出现差异或重复率高而少问次数低 | 检查数据目录权限、Once 回执、候选与激活数、原生规则优先级及 `aeba_suspended`。扩展判断超过 250 ms 会回退到原生审批。降低并发复现并保留异常记录 |

## 附录 A · 提取和切分代码

下列代码由第 2 节自动提取。若只验证第 3、4 节的合成样例，可跳过数据下载和 `python prepare.py`，仍需执行两个 `awk` 提取命令。

<details>
<summary>展开 prepare.py</summary>

```python
import argparse, collections, hashlib, json, os
from pathlib import Path
import duckdb

a = argparse.ArgumentParser()
a.add_argument("--limit", type=int, default=10, help="0 = all groups")
a.add_argument("--roots", type=Path, help="verified session_id -> POSIX repository root")
a.add_argument("--out", type=Path, default=Path("cases.json"))
args = a.parse_args()
assert args.limit >= 0
cross = args.roots is not None
roots = json.loads(args.roots.read_text()) if cross else {}
db = duckdb.connect()
db.execute("SET threads=2")
db.execute("SET memory_limit='2GB'")
for table in ("sessions", "conversations"):
    db.read_parquet(str(Path(os.environ["DATA"]) / (table + ".parquet"))).create_view(table)
print("agents", db.execute("SELECT agent,count(*) FROM sessions GROUP BY 1 ORDER BY 2 DESC").fetchall())
rows = db.execute("""
WITH t AS (
  SELECT c.session_id, s.user_id, s.repo_id, c.tool_name, c.file_path, c.timestamp,
         row_number() OVER (PARTITION BY c.session_id ORDER BY c.turn_number,c.turn_id) AS pos,
         count(*) OVER (PARTITION BY c.session_id,c.tool_call_id) AS copies,
         c.tool_call_id AS cid
  FROM conversations c JOIN sessions s USING(session_id)
  WHERE c.turn_type='tool_use'
    AND regexp_replace(lower(s.agent),'[^a-z]','','g')='claudecode'
    AND NOT coalesce(s.compact_transcript_delta_only,false)
)
SELECT session_id,user_id,repo_id,min(timestamp),max(timestamp),count(timestamp),count(*),
       list(struct_pack(pos:=pos, path:=file_path, copies:=copies, cid:=cid)
            ORDER BY pos) FILTER (WHERE tool_name='Edit')
FROM t GROUP BY 1,2,3 ORDER BY 1
""").fetchall()

blocked = set("credentials credentials.json secrets secrets.json id_rsa id_ed25519 "
              "authorized_keys settings.json settings.local.json aeba.sqlite3".split())
def target(p, sid):
    if not p or "\\" in p or ":" in p or any(not c.isprintable() for c in p):
        return None
    if cross and p.startswith("/"):
        prefix = roots[sid].rstrip("/") + "/"
        if not p.startswith(prefix):
            return None
        p = p[len(prefix):]
        if p.startswith("/"):
            return None
    for part in p.removeprefix("/").split("/"):
        if not part or part.startswith(".") or part.lower() in blocked:
            return None
        if part.lower().endswith((".key",".pem",".p12",".pfx",".kdbx")):
            return None
    return p

stats = collections.Counter()
groups = collections.defaultdict(list)
for sid, user, repo, lo, hi, timed, total, edits in rows:
    stats.update(sessions=1, tools=total, edits=len(edits or []))
    if cross:
        root = roots.get(sid)
        if (not user or str(user).strip().lower() in {"","unknown","none","null","[redacted]"}
                or not repo or timed != total or not isinstance(root, str)
                or not root.startswith("/") or not root.strip("/")
                or any(x in {"",".",".."} for x in root.rstrip("/")[1:].split("/"))):
            stats["unverified_sessions"] += 1
            continue
    actions = []
    for e in edits or []:
        if not (e["cid"] or "").strip() or e["copies"] != 1:
            stats["bad_id"] += 1
            continue
        path = target(e["path"], sid)
        if path is None:
            stats["bad_path"] += 1
            continue
        actions.append((e["pos"], path))
        stats["kept_edits"] += 1
    groups[(user, repo) if cross else (sid,)].append((lo,hi,sid,total,actions))

cases = []
for key in sorted(groups, key=lambda k: hashlib.sha256(json.dumps(k).encode()).digest()):
    seq = groups[key]
    if cross:
        seq.sort()
        cut = max(1, len(seq)*3//5)
        if cut == len(seq) or max(r[1] for r in seq[:cut]) >= min(r[0] for r in seq[cut:]):
            stats["short_or_overlapping_groups"] += 1
            continue
        train = [p for r in seq[:cut] for _,p in r[4]]
        test = [p for r in seq[cut:] for _,p in r[4]]
        held = sum(r[3] for r in seq[cut:])
    else:
        _,_,_,total,actions = seq[0]
        cut = total*3//5
        train = [p for i,p in actions if i <= cut]
        test = [p for i,p in actions if i > cut]
        held = total-cut
    stats["all_held_tools"] += held
    if not test:
        stats["no_test_edit"] += 1
        continue
    ids = {}
    cases.append([len(train), [ids.setdefault(p,len(ids)) for p in train+test], held])
print("funnel", dict(stats), "eligible_groups", len(cases))
if not cases:
    raise SystemExit("No test edits. Check agent spelling, file_path, tool_call_id and verified roots.")
sample = cases[:args.limit or None]
args.out.write_text(json.dumps(sample))
E = sum(len(x)-n for n,x,_ in sample)
T = sum(t for _,_,t in sample)
for k in (1,2,3):
    hits = 0
    for n,x,_ in sample:
        counts = collections.Counter(x[:n])
        hits += sum(counts[p] >= k for p in x[n:])
    print(dict(groups=len(sample), k=k, E=E, T=T, repeat=hits, repeat_per_edit=hits/E,
               repeat_per_selected_tool=hits/T))
```

</details>

## 附录 B · CodeAgent 回放测试

<details>
<summary>展开 replay.rs</summary>

```rust
#[tokio::test]
async fn swechat_edit() {
    use std::{env, fs, sync::atomic::{AtomicUsize, Ordering}, time::Duration};

    struct CountAsk(AtomicUsize);
    impl AutoClassifier for CountAsk {
        fn classify<'a>(&'a self, eval: &'a Evaluation) -> PermissionFuture<'a, AutoClassify> {
            if eval.request.tool_name == "Read" {
                return Box::pin(async { Ok(AutoClassify::Allow) });
            }
            assert_eq!(eval.request.tool_name, "Edit");
            self.0.fetch_add(1, Ordering::Relaxed);
            Box::pin(async { Ok(AutoClassify::Ask) })
        }
    }

    let raw = fs::read(env::var("CASES").unwrap()).unwrap();
    let groups: Vec<(usize, Vec<u32>, usize)> = serde_json::from_slice(&raw).unwrap();
    let mode = env::var("EVAL_MODE").unwrap_or_else(|_| "default".into());
    let k: usize = env::var("MIN_SUPPORT").unwrap_or_else(|_| "1".into()).parse().unwrap();
    assert!(matches!(mode.as_str(), "auto" | "default") && !groups.is_empty());
    for (g, (n, ids, tools)) in groups.into_iter().enumerate() {
        assert!(n < ids.len() && tools >= ids.len()-n);
        for enabled in [false, true] {
            let data = tempfile::tempdir().unwrap();
            let dir = data.path();
            manage(dir, if enabled { "on" } else { "off" }).unwrap();
            let judge = Arc::new(CountAsk(AtomicUsize::new(0)));
            let c = Chain::mount_aeba_files(PermissionConfig {
                auto_classifier: Some(judge.clone()),
                ..PermissionConfig::default()
            }, dir).await;
            c.set_mode("default").await;
            let (mut asks, mut judge_calls, mut activated) = (0usize, 0usize, 0usize);
            for (i, fid) in ids.iter().enumerate() {
                if i == n {
                    if enabled && n > 0 {
                        let prefix = format!("批准 {n}，");
                        tokio::time::timeout(Duration::from_secs(10), async {
                            while !manage(dir, "stats").unwrap().starts_with(&prefix) {
                                tokio::time::sleep(Duration::from_millis(25)).await;
                            }
                        }).await.expect("training evidence missing");
                        manage(dir, "learn").unwrap();
                        let review = manage(dir, "review").unwrap();
                        for row in review.lines() {
                            let mut fields = row.split_whitespace();
                            let id: i64 = fields.next().unwrap().parse().unwrap();
                            assert_eq!(fields.next(), Some("candidate"));
                            let support: usize = row.rsplit_once(" approvals=").unwrap().1
                                .split_whitespace().next().unwrap().parse().unwrap();
                            if k > 0 && support >= k {
                                manage(dir, &format!("activate {id}")).unwrap();
                                activated += 1;
                            }
                        }
                    }
                    if mode == "auto" { c.set_mode("auto").await; }
                }
                let p = format!("doc{fid}.txt");
                let f = c.workspace.join(&p);
                if !f.exists() { fs::write(&f, "initial").unwrap(); }
                let old = fs::read_to_string(&f).unwrap();
                let new = format!("value-{i}");
                let read = c.call("Read", &format!("r{i}"), json!({"file_path":p}));
                let r = run_without_approval(&c, read, "Read").await;
                assert!(!completed(r, "Read").is_error);
                let before = judge.0.load(Ordering::Relaxed);
                let id = format!("e{i}");
                let mut h = c.start(c.call("Edit", &id,
                    json!({"file_path":p,"old_string":old,"new_string":new})));
                let out = tokio::select! {
                    done = &mut h => {
                        assert!(i >= n, "expected a training prompt");
                        done.unwrap()
                    }
                    q = c.wait_pending() => {
                        assert_eq!(q.call_id.as_deref(), Some(id.as_str()));
                        if i >= n { asks += 1; }
                        c.reply(&q.id, ReplyChoice::Once).await;
                        h.await.unwrap()
                    }
                };
                assert!(!completed(verdict(&out), "Edit").is_error);
                assert_eq!(fs::read_to_string(f).unwrap(), new);
                if i >= n { judge_calls += judge.0.load(Ordering::Relaxed) - before; }
            }
            assert_no_pending(&c).await;
            println!("SWECHAT {}", json!({"group":g, "mode":mode, "k":k, "on":enabled,
                "train":n, "E":ids.len()-n, "T":tools, "asks":asks,
                "classifier_calls":judge_calls, "activated":activated}));
        }
    }
}
```

</details>

数据来源为 Baumann 等的 [SWE-chat 论文](https://arxiv.org/abs/2604.20779)、[官方实现](https://github.com/SALT-NLP/SWE-chat) 和 [Hugging Face 数据卡](https://huggingface.co/datasets/SALT-NLP/SWE-chat)。分组、时间切分、模拟授权策略和评价指标由本实验定义。
