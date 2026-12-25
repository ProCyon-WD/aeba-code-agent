# 在 SWE-chat v2 上测 CodeAgent AEBA 的会话内审批效果

先用 **10 个 Session** 跑通流程，再扩大到 100 个。主实验每个 Session 从空规则库开始，**新增 3 条待学习批准就调用 LLM，候选通过校验后立即激活**。记录同一条轨迹上 AEBA 能覆盖的历史批准、原生 Auto 会转人工的次数、可省的 Judge Token 和潜在误放。以下没有真实数据集上的效果结论。

- [实验工具](../tools/swechat_v2/)使用独立构建目录和临时数据库。不会执行历史命令、写入历史文件或修改产品中的审批偏好。
- 想先跑通，按第 1 至 4 节走。默认模拟模型，只有 `--live` 才请求指定的模型。**真跑时打标和离线学习都花 Token。**
- 只需旧版手工激活、无模型的文件工具对照时，见[早期实验](swe-chat.md)。两份指南的标签与分母有区别。

## 1. 在 Mac 或 Linux 上构建并自检

使用 Git、Python 3.11 或 3.12、Rust stable 和本机 C 编译工具链。Mac 可用 Xcode Command Line Tools。预留两张数据表约 6.5 GB，另留 Rust 构建、DuckDB 临时文件、模型缓存和 JSONL 的空间。用同一 Bash 终端逐段执行。已有该分支的干净检出时，直接从仓库根目录的 `ROOT=...` 开始。

```bash
git clone --branch feat/aeba-approval https://github.com/ProCyon-WD/aeba-code-agent.git
cd aeba-code-agent
ROOT="$(git rev-parse --show-toplevel)"
S="$ROOT/tools/swechat_v2"
umask 077
LAB="$(mktemp -d "$HOME/swechat-v2.XXXXXXXX")"
echo "实验目录 $LAB"
mkdir -p "$LAB/data" "$LAB/tmp"
export TMPDIR="$(cd "$LAB/tmp" && pwd -P)"
git -C "$ROOT" rev-parse HEAD > "$LAB/code.rev"
cd "$LAB"
python3 -m venv .venv
source .venv/bin/activate
python -m pip install 'duckdb==1.4.3' 'huggingface_hub>=1,<2'
python -m pip freeze > packages.txt
python -V
rustc -V
cargo -V

BUILD=swechat-v2
python -B "$S/build.py" --name "$BUILD" --crates-io
BIN="$ROOT/.local-build/$BUILD/AgentCore/target/debug/swechat-replay"
python -B "$S/prepare.py" --self-test
python -B "$S/llm.py"
python -B "$S/run.py" smoke --bin "$BIN"
```

构建脚本通过 [workspace.py](../tools/workspace.py) 复制三个 Rust 工作区，只在副本中给 AEBA 包加实验二进制和依赖。`--crates-io` 禁用副本里的默认镜像配置，需要该镜像时省略它。构建名必须未使用，重建时同时更新 `BUILD` 和 `BIN`。用同一版本的脚本和二进制。

自检依次覆盖合成 Parquet、回环 HTTP 接口、合成 Session 回放。第一项打印 `prepare self-test passed`，第二项成功时无输出，第三项 A、B 各有 `activated=1`、`positive_hits=2`、`sessions_no_activation=1`。夹具故意安排了一次已拒绝动作命中规则，预期 `hit_user-rejected=1`。这些数字只用于验收程序。

## 2. 固定数据版本并生成轨迹 A

在 [SWE-chat 数据集页](https://huggingface.co/datasets/SALT-NLP/SWE-chat) 申请访问并遵守其使用条件。固定 [v2 快照](https://huggingface.co/datasets/SALT-NLP/SWE-chat/tree/df393df57195593d4227aefc31f691f01d4b81a5)。已有相同版本的两张表时，指定 `DATA` 并跳过登录和下载。

```bash
DATA="$LAB/data"
REV=df393df57195593d4227aefc31f691f01d4b81a5
echo "$REV" > "$LAB/data.rev"
hf auth login
hf download SALT-NLP/SWE-chat sessions.parquet conversations.parquet \
  --repo-type dataset --revision "$REV" --local-dir "$DATA"
```

首轮只抽取 Claude Code 主轨迹中有工具调用的 Session。排除 `compact_transcript_delta_only`，不合并子代理表。按 `sha256(seed + ":" + session_id)` 排序取前 K 个，保留短会话和不含编辑的会话。会话内按 `turn_number` 排序，以同会话内唯一的 `tool_call_id` 配对，拒绝用将来的结果补当前参数。字段见[数据字典](https://huggingface.co/datasets/SALT-NLP/SWE-chat/blob/df393df57195593d4227aefc31f691f01d4b81a5/README.md)。

```bash
K=10
D="$LAB/k$K"
mkdir "$D"
python -B "$S/prepare.py" --data "$DATA" --out "$D/A.jsonl" \
  --limit "$K" --seed 42 --infer-writes --include-query > "$D/prepare.json"
cat "$D/prepare.json"
```

`--include-query` 尝试附带最近可识别的用户原话，遇到摘要、系统消息等边界就重置。过滤后仍可能错配，学习器还会丢弃超过 4096 字节或格式不合规的 query。省略该参数可测无 query 的推断学习。`--infer-writes` 的假设见第 5 节。

**先看** `calls`、`edits`、`write_unknown`、`executed`、`reject`、`unknown`、`cancelled`，稀疏计数缺项按 0 处理。A 中保留的是抽取后的工具参数、原始结果类别和顺序，原始 Parquet 不变。只根据结果开头 512 个字符匹配模板，不输出完整工具结果。模型请求前可以先用模拟响应检查这一批有没有学习机会。

```bash
python -B "$S/run.py" label --bin "$BIN" --input "$D/A.jsonl" --out "$D/dry-label"
python -B "$S/run.py" score --bin "$BIN" --input "$D/dry-label/B.jsonl" \
  --every 3 --out "$D/dry-n3"
```

如果 A 的 `eligible_known` 或 `learn_calls` 为 0，先查工具名、路径、配对和每个会话的证据量，再扩大样本。模拟 Judge 默认放行普通输入，模拟学习器选择所有可用证据。不要把这次输出混进正式结果。

## 3. 原生 Auto 打标一次，生成轨迹 B

**Auto 确实会返回 Deny。** [分类器](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_modes/model_auto_classifier.rs) 读取工具名和入参，拼接后取前 4000 个字符，可输出 Allow、Ask、Deny。[AutoMode](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/permission_modes/auto_mode.rs) 在会话内计数，分类器连续拒绝达到 3 次或累计达到 20 次时，当次改为 Ask。分类器 Allow 或 Ask 清零连续次数。这个阈值针对分类器分支，显式拒绝规则另算。

**用整条权限预检最终的 Allow 打标。** 原轨迹和新决策分别保存为 `outcome`、`original_label`、`native_decision`、`label`。只改 B 的 `label`，保留原始顺序与结果。用 `judge.calls` 区分是否真的请求了 Judge，缺项为 0。

| 原轨迹结果 | A 的标签 | B 的处理 | 是否可作为学习证据 |
| --- | --- | --- | --- |
| 匹配用户拒绝模板 | `user-rejected` | 跳过 Auto，保持拒绝 | 未命中时按拒绝回写，不能成为正例 |
| 识别到执行迹象，含部分执行失败 | `user-approved` 代理 | 仅 Allow 改成 `auto-approved`，Ask、Deny、Deferred、无法映射均保持原标签 | 两类批准等权参与，限可匹配且未豁免的调用 |
| 取消、中断、未知、配对失败 | `cancelled` 或 `unknown` | 如能预检，仍只将 Allow 改成 `auto-approved` | 缺少原始依据，A、B 均不训练、不计正例或拒绝命中，保留在总量中 |

执行失败和审批被拒是两个事件。模板识别到的执行结果不能证明有人点过批准，拒绝文本也可能出现在中断流程。用 `prompt_pushback`、一般报错或一次命令退出码推断人工拒绝都会引入偏差。建议逐条核查潜在误放以及部分随机抽样的正例、未知例。

### 选择模型并限制费用

下面要求一个已启动、兼容 Chat Completions 的服务。示例地址指向本机，在终端填入实际模型 ID。允许 HTTPS 或回环 HTTP，基础地址包含服务需要的 `/v1` 等前缀，脚本会追加 `/chat/completions`。可选凭据用环境变量 `AEBA_LAB_API_KEY`。模型需要支持 system/user 消息、`temperature=0`、`max_tokens`（Judge 256，学习 4096）并返回 `finish_reason=stop` 与 `usage.prompt_tokens/completion_tokens`。两阶段使用同一端点和模型版本。

**先确认数据使用范围。** Judge 能看到工具参数内的源码、路径、命令或凭据，学习器能看到路径、操作、来源和可选用户原话。默认优先用本机模型。若端点无权接收这些数据，请勿上传。省略 `--include-query` 仍会保留工具参数。原始表、JSONL、缓存、日志和密钥都留在私有目录。

```bash
export AEBA_LAB_BASE_URL=http://127.0.0.1:8000/v1
read -r -p "模型 ID " AEBA_LAB_MODEL
export AEBA_LAB_MODEL
# 需要密钥时执行以下三行
# read -rs -p "API key " AEBA_LAB_API_KEY
# echo
# export AEBA_LAB_API_KEY
CACHE="$LAB/model.sqlite3"
JUDGE_CAP=2000
LEARN_CAP=500
python -B "$S/run.py" label --bin "$BIN" --input "$D/A.jsonl" \
  --out "$D/label" --live --max-calls "$JUDGE_CAP" --cache "$CACHE"
```

`$D/label/B.jsonl` 同时保存两个视图，后面只读这一个文件。检查 `$D/label/summary.json` 中的 `mock=false`、`native_allow`、`native_ask`、`native_deny`、`native_skipped_reject`、`native_unmapped`、`judge_calls`、`judge_tokens`。核对跳过的拒绝数量与 `prepare.json` 中的 `reject` 一致。

## 4. 在 A 和 B 上回放 AEBA

```bash
score_at() {
  python -B "$S/run.py" score --bin "$BIN" --input "$D/label/B.jsonl" \
    --every "$1" --out "$D/n$1" --live --max-calls "$LEARN_CAP" --cache "$CACHE"
}
score_at 3
```

每次 `score` 同时跑 A 和 B，各自从空库开始。AEBA 关闭的对照直接取同一批冻结的历史标签与原生预检，豁免次数和学习开销均为 0。AEBA 开启时按序测哪些调用会命中，未命中沿用对照。A 没有可观测的原生 Judge 成本，只报覆盖和学习成本。B 用实际记录的原生 Judge 用量估算净节省。两组的批准证据可能完全相同，学习器看到的来源不同，**A、B 总命中率接近也可能是合理结果**。

先确认主实验的样本量、风险事件和费用，再按需做对照。下面三次调用各有独立请求上限，不会重复生成 B。

```bash
score_at 2
score_at 5
score_at 10
python - "$D" <<'PY'
import json, sys
from pathlib import Path
keys = ["sessions", "calls", "eligible_known", "sessions_no_activation",
        "positive_hits", "hit_user-rejected", "eligible_user-rejected",
        "positive_hits_without_denies", "ask_hits", "native_asks_executed",
        "deny_conflicts", "learn_tokens", "saved_judge_tokens", "net_tokens"]
print("N", "arm", *keys, sep="\t")
for n in (2, 3, 5, 10):
    path = Path(sys.argv[1]) / f"n{n}" / "summary.json"
    if path.is_file():
        for arm, r in json.loads(path.read_text())["results"].items():
            print(n, arm, *(r.get(k, "-") for k in keys), sep="\t")
PY
```

### 容量、续跑与扩大样本

- `--max-calls` 是**这一条命令**最多新发出的 HTTP 请求次数，两个组在一次 score 中共享上限。示例数值是保险上限，不能控制金额或 Token 总量。按本地预算调整。未开 `--live` 时不访问模型。
- `requests_this_run` 是实际新发请求数。相同阶段、会话、位置、批次、请求参数和端点的响应可以复用，缓存中的原始模型用量仍计入各组的逻辑成本。不要把几次统计的逻辑 Token 相加当成账单。缓存包含模型原文，换模型版本或清洗方式时换新缓存。
- 超限、网络失败、截断或缺失用量会中止。只有存在完整 `summary.json` 的目录才用于出报告。保持输入和缓存不变，把失败目录移到新的归档名，再重跑这一条命令，成功响应会复用。若学习器格式校验失败且缓存里已有错误响应，先排查服务的 JSON 输出，再换缓存重跑对应阶段。输出目录和 A 文件不能重名。
- 扩到 100 个会话时，从第 2 节 `K=10` 那组命令重新开始，将 K 改成 100，无需重新下载或构建。固定种子下前 10 个会话已包含在 100 个中，不要合并两次统计。确认消耗后再考虑 `K=0`，它代表所有符合筛选条件的会话。全量先估算 Judge 调用上界 `calls - reject`，再按试跑的平均用量预算。若根据试跑调参，正式评估另选不重叠的会话，并记录抽样方式。

## 5. 回放与产品的差异

| 环节 | 实验约定 |
| --- | --- |
| Auto 打标 | 使用 [PermissionEvaluatePlugin 和 ModelAutoClassifier](../AgentCore/crates/core/plugins/agent-permissions-and-security/permission/src/) 的交互式 Auto 预检、原生提示词、解析与会话计数。模型传输改用 Python。根据历史参数合成工具注册，Read、Glob、Grep、LS 视为只读，其余按可变更处理。只跑一次预检，不载入个人权限规则、不执行工具、不走后续人工审批或执行前复检 |
| 会话隔离 | 一个 Session、一条实验分支、一次回放对应一个临时进程和空数据库。使用合成主代理身份和工作目录，不继承别的会话、工作区或频率的规则 |
| AEBA 范围 | Auto 可评估范围比 AEBA 大。AEBA 通过 Default 模式下的原生规则扩展点，复用 [matcher](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/matcher.rs) 和 [Store](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/store.rs)。仅内置 Edit 和可推断操作类型的 Write 能进入匹配。其他工具保留在全量分母 |
| 文件状态 | Edit 假设已有文件。开启 `--infer-writes` 时，仅当紧邻前一次调用已完成、没有并发歧义且路径完全相同，才按 Read 明示不存在推断 create，按 Read 读到内容或 Edit、Write 成功推断 overwrite。无把握时记为 `write_unknown`，不拿本次结果倒推。可省略该参数做仅 Edit 对照 |
| 路径与上下文 | 用临时空文件模拟存在状态。绝对路径放进 `__abs__/` 命名空间，尽量同步替换 query 中的同一完整绝对目标。拒绝可疑路径和敏感文件。无法还原原仓库的软链接、大小写、目录边界和全部工具输入校验 |
| 因果顺序 | 每次只用此前已到达的结果。若第 4 次调用先于第 3 个结果发起，第 4 次看不到该结果。先匹配，再于 `result_seq` 回写未命中的已知反馈。命中不自我强化，命中历史拒绝时只记风险。历史执行但原生 Deny 的调用保留批准代理，未命中时仍可参与学习 |
| 学习与激活 | 由实验适配器写入模拟审批，给 [LLM 学习器](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/learning.rs) 补充 `approval_source` 和来源说明。复用原有输出校验、证据计数、候选生成和激活命令。普通推断至少要同一目标和操作的两条有效支持，明确长期指令有独立校验。**只有实验自动激活，产品仍需人工审阅** |

### 为什么选每 3 条

计数单位是当前 Session 中**新增且仍处于 pending 的有效批准证据**。读文件、拒绝、未知反馈、已有规则豁免都不会凑数。两条是普通推断的最低支持数，三条可以容纳一次对其他目标的操作，同时比十条更早给短会话留下命中机会。三个不同目标仍可能一条规则都学不到。

原产品的 [默认阈值为 10](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/store/settings.rs)，[调度器](../AgentCore/crates/core/plugins/agent-permissions-and-security/aeba/src/store/offline.rs) 还有 60 秒等待触发。回放速度和真实开发时间相差很大，实验只按数量触发，同步等学习完成后再处理后续事件，不模拟后台延迟，不在会话末尾强制补学。原有分批上限为 8，较长 query 也可能拆批，一次触发可能发起多次请求。

N=3 是预设起点。N=2 用来测更早学习的代价，N=5、10 测少发请求能否弥补少命中的损失。固定其他条件后，先看风险与覆盖量，再比较 `ask_hits` 和 `net_tokens`。若短会话大量未激活，结合 `tail` 判断是没攒够证据，还是模型筛选后目标不重复。

## 6. 结果怎么读

每个 `nN` 目录有总表 `summary.json`、每会话每组一行的 `sessions.jsonl`、逐次预检及结果回写的 `events.jsonl`。以 `session_id + arm + seq` 关联，事件中带 `hit` 的行是预检，带 `result_seq` 的行是回写。总表 `results.A` 和 `results.B` 按调用数汇总。分母为 0 时比率为 `null`。

| 要观察的量 | 计算与注意点 |
| --- | --- |
| 有效覆盖 | `known` 只算成功配对且能识别为执行或拒绝的调用。`eligible_known` 再要求进入 AEBA 匹配范围。核对 `eligible_Edit`、`eligible_Write`、`write_unknown`、`unscored`，前两项也可能含未知结果 |
| 学习过程 | `evidence_user-approved`、`evidence_auto-approved` 统计进入待学队列的批准。`learn_calls`、`activated`、`explicit`、`sessions_no_activation`、`tail` 分别统计学习请求、激活、明确指令激活、未激活会话和会话末剩余证据 |
| 全量与范围内命中 | `positive_hits` 为两类已知批准命中之和。`hits_per_all` 分母为全部调用，`hits_per_eligible_known` 分母为范围内已知结果，含拒绝。B 建议另报 `positive_hits_without_denies / calls`，剔除原生拒绝冲突 |
| 按来源分组 | `user_proxy_rate` 和 B 的 `auto_rate` 分母是对应标签下的全部已知调用，含 AEBA 范围外工具。来源占比随重打标变化，不能把 A、B 的人工代理比例差直接当成减少打断的效果 |
| 预计减少人工确认 | 优先看 B 的 `ask_hits / native_asks_executed`，即 `ask_coverage`。分母是原生 Ask 且有历史执行证据的调用。另列潜在误放，不把历史拒绝当成节省 |
| 潜在误放 | `hit_user-rejected / eligible_user-rejected` 即 `reject_hit_rate`，同时报告分子分母。B 再看 `retained_denies` 和其中被命中的 `deny_conflicts`。命中未知结果记 `hits_unknown`。拒绝样本稀少时，0 次命中也不能证明安全 |
| Token 收益 | B 的 `saved_judge_tokens` 只计已知执行、命中且原生 Allow 或 Ask 的实际 Judge 用量。`net_tokens = saved_judge_tokens - learn_tokens`，`net_ratio = net_tokens / judge_tokens`。学习开销含输入和输出。按不同单价计费时另算金额 |

可在本机按事件定位需要复核的样本，避免输出原始工具内容。

```bash
python - "$D/n3/events.jsonl" <<'PY'
import json, sys
with open(sys.argv[1]) as stream:
    for line in stream:
        e = json.loads(line)
        if e.get("hit") and (e["label"] == "user-rejected" or e["native"] == "deny"):
            print(e["session_id"], e["arm"], e["seq"], e["label"], e["native"])
PY
```

报告中记录代码提交、数据 revision、样本量、种子、工具覆盖、query 开关、模型版本和频率。除总量外，建议按 Session 配对比较，单列未激活会话，避免少数长轨迹主导判断。固定轨迹无法推演真实放行或拒绝后的新策略、后续拒绝计数与重试，也无法还原实际人工授权。因此结论限于**历史轨迹上的潜在覆盖、风险和首轮审批 Token 估算**。
