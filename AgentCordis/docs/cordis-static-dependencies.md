# Cordis 构建前依赖检查

Cordis 官方构建工具 `cordis-build` 提供静态装配检查器和 `cordis` CLI。CLI 提前检查计划并打印依赖树；应用在 `build.rs` 中检查并生成实际使用的依赖，构成编译门禁。发现循环、缺少提供方或重复提供方时返回错误。检查通过后，插件仍由原有生命周期启动，缺少运行期服务时仍会进入 `Pending`。

例如，工具插件需要存储服务，而存储插件也声明启动前需要工具服务，两个插件就无法执行初始化。检查器会指出这条闭合路径，并标出每条依赖在计划文件中的位置。

## 从同一份计划生成运行时依赖

`cordis-plan.toml` 描述一次确定的装配。`contracts` 把服务名称映射到应用中的 Rust 服务类型；插件声明自己提供什么、启动前需要什么。省略 `realm` 时使用 `root`。

```toml
version = 1

[contracts]
"example.storage" = "crate::Storage"

[[plugins]]
id = "storage"
provides = [{ service = "example.storage" }]

[[plugins]]
id = "tools"
requires = [{ service = "example.storage" }]
```

在应用的 `Cargo.toml` 中把 `cordis-rs` 作为普通依赖、`cordis-build` 作为构建依赖。在 `build.rs` 中接入生成器：

```rust
fn main() {
    println!("cargo:rerun-if-changed=cordis-plan.toml"); // 计划变化后重新检查
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    cordis_build::generate("cordis-plan.toml", output.join("dependencies.rs"))
        .unwrap_or_else(|error| panic!("Cordis dependency check failed:\n{error}")); // 失败即终止当前 crate 构建
}
```

插件通过生成的入口声明依赖：

```rust
mod checked {
    include!(concat!(env!("OUT_DIR"), "/dependencies.rs")); // 引入已检查的声明
}

// 放在 tools 插件的 Plugin 实现中：
fn inject(&self, _: &()) -> cordis_rs::InjectSpec {
    checked::inject("tools", |_, _| unreachable!("this plan uses root realms")) // 当前计划只使用根服务位置
}
```

检查器和 `inject` 读取同一份声明。生成代码还会在编译时校验活动插件和 `external` 声明涉及的服务类型的 `Service::NAME`，包括没有活动消费者的外部服务，避免计划名称与 Rust 类型名称不同。完整可运行例子见 [cordis-static-plan](../examples/plugins/cordis-static-plan/src/main.rs)。

沿用上例，在仓库根目录运行：

```sh
cargo run --locked -p cordis-static-plan
```

`provides` 表达插件对装配的承诺。插件仍需在 `apply` 中实际发布服务；静态检查无法证明所有初始化分支都能成功发布。宿主需要按这份计划装配实例，并让这些实例使用生成的依赖声明。额外手写的 `InjectSpec`、动态挂载和未声明的发布不在这份检查结果的覆盖范围内。

## CLI 预检与构建门禁

从仓库安装 CLI：

```sh
cargo install --path crates/cordis-build --bin cordis
cordis check-deps --plan examples/plugins/cordis-static-plan/cordis-plan.toml
cordis build --plan examples/plugins/cordis-static-plan/cordis-plan.toml -- cargo build -p cordis-static-plan
```

`check-deps` 成功返回 `0`，计划或输出错误返回 `1`，命令用法错误返回 `2`。`build` 检查通过并完成依赖树输出后才启动后面的命令。如果标准输出指向只读文件，两个命令都返回 `1`，子构建不会启动。省略 `-- COMMAND ARGS...` 时执行 `cargo build`，仅传入 `--` 时返回用法错误。命令启动失败返回 `1`。

Unix 上，构建命令直接替换 `cordis` 进程，保留 PID、退出码和信号语义，调用方对该 PID 的取消仍作用于构建命令。Windows 上，`cordis` 等待构建命令，保留其 `0..255` 退出码，其他退出状态返回 `1`；需要取消时，调用方应终止整个进程树。

参数通过 `Command::args` 传递。普通可执行文件不经过 Shell 拼接；Windows 的 `.bat`、`.cmd` 入口由 Rust 标准库交给 `cmd.exe`，按批处理规则转义和解析参数。批处理内部如何展开参数仍由脚本负责，不能把它当作普通可执行文件的参数数组。

`cordis build` 对启动命令前读取的计划做一次预检，不锁定计划文件，也不约束任意后续命令如何读取它。需要构建门禁时，应用必须接入上述 `build.rs`，传播 `generate` 的错误，并使用生成的依赖声明。生成器检查和生成使用同一次读取的计划；预检后文件被替换时，构建脚本会检查它实际读取的新计划。

例如，CLI 检查无环计划后，另一个进程将文件替换成循环计划：独立 CLI 仍会启动命令；已接入的 `build.rs` 会拒绝新计划，使当前应用源码不进入编译。直接执行 `cargo build` 也受这道门禁约束。Cargo 会先编译构建工具及其依赖，这个边界不能阻止工作区其他 crate 的并行编译。

例如，把上例的 `storage` 增加为依赖 `tools` 提供的服务时，输出形式如下；行列以实际声明为准：

```text
Cordis startup dependencies: cordis-plan.toml (consumer -> provider; required only)
storage
  tools --[example.tools@root at cordis-plan.toml:10:24]
    storage --[example.storage@root at cordis-plan.toml:15:24] [cycle]
dependency cycle [storage, tools]: storage --[example.tools@root at ...]--> tools --[example.storage@root at ...]--> storage
```

依赖树中的箭头表示“消费者等待提供者”。先从未被其他插件依赖的节点展开，再遍历剩余节点以覆盖循环分量。已展开的共享节点标记为 `already expanded`，遇到当前路径中的节点标记为 `cycle`，树始终有限。深度超过 20 时限制缩进并显示真实深度。

## 服务位置、可选依赖和条件

服务按 `(service, realm)` 精确匹配。例如，`storage@session-a` 与 `storage@session-b` 是两个位置；缺少所需位置时检查失败。每个活动位置允许一个提供方，插件提供方与外部提供方重复也会失败。有歧义的位置不用于推导依赖边，其余确定的闭环仍独立报告。

```toml
[conditions]
debug = false

[[external]]
service = "example.storage"
realm = "session-a"

[[plugins]]
id = "session-tools"
requires = [{ service = "example.storage", realm = "session-a" }]

[[plugins]]
id = "debug-tools"
when = "debug"
enabled = true
```

`external` 表示装配前由宿主或计划外组件提供的服务。它是明确的外部前提，检查器不会启动或验证这个服务。`enabled = false` 和条件值为 `false` 的插件不进入活动图，也不会生成可调用的插件依赖分支。条件引用必须在 `[conditions]` 中定义；首版条件是计划内固定布尔值，不读取 Cargo feature 或环境变量。

`optional = true` 的依赖会生成 `.optional::<S>()` 或 `.optional_in::<S>()`，允许提供方缺失，并从启动阻塞环检查中排除。它们仍受已有运行期服务发布检查约束。相同服务可以在不同 realm 各声明一次，同一位置重复声明会报错。

非根位置生成器调用 `inject(id, realm)` 的第二个参数，传入服务名和逻辑 realm 名。宿主为每种服务创建对应的 `ServiceRealm`，用这两个字符串查询同一张映射表；提供方和消费者必须使用相同映射。错误的服务类型会由 `require_in` 校验并报错。逻辑名称本身不会自动创建运行期服务位置。

## 检查过程与边界

1. 解析版本化 TOML，拒绝未知字段、非法名称或 Rust 类型路径，并检查插件标识和条件引用。
2. 选择活动插件，登记服务提供位置及显式外部服务，拒绝重名和歧义。
3. 为每条必需依赖查找提供方，找不到时报告声明位置。
4. 通过非递归强连通分量分析检查依赖图，每个循环分量输出全部成员及至少一条闭合路径。
5. 检查成功后生成类型化依赖声明，或允许 CLI 执行后续构建命令。

图遍历使用非递归 Kosaraju 算法，时间为 `O(V + E)`；名称索引、排序和稳定输出另有有序映射开销。依赖树按插件标识和服务位置排序。诊断中的标识符、文件路径和 TOML 错误片段均转义控制字符，保留诊断自身的换行结构。重复声明始终指向源码中最早的位置。文件位置由 TOML 字节范围换算为从 1 开始的行列，列按 Unicode 字符计数。解析时一次构建行首与 UTF-8 累积字节差索引，定位时用二分查询，避免反复扫描超长行。

首版检查覆盖固定计划中的启动依赖。运行期服务撤回、初始化失败、任意 Rust 配置分支、热加载新增插件和跨进程服务可用性仍由各自机制处理。本能力不增加等待超时、告警、自动重启或两阶段初始化。

回归包括无环链和菱形图、可选依赖、自环、双节点和多节点环、多组独立环、停用和条件、服务位置及外部声明、缺失和重复提供方、源位置、深层树、CLI 退出码与构建阻断。`scripts/check_cordis_static_plan.py` 进一步通过真实 Cargo 构建验证：带注释类型路径的有效计划能运行、成环时先于应用源码报错、活动插件或外部声明的服务名称不一致时编译失败。脚本先按根锁文件运行示例，准备依赖缓存并验证消费者在服务发布后自行启动；临时夹具复用根 `Cargo.lock`，离线裁剪后核对版本、来源与校验和，再用 `--locked` 构建。验收检查在 Python 优化模式下仍会执行。

Cargo 超时后先回收本次命令的进程组（Windows 使用 Job），再清理临时夹具。POSIX 的 SIGTERM 进入相同清理路径并返回 `143`，清理期间忽略重复 SIGTERM。示例无论激活成功或失败，都会尝试卸载已有实例并检查清理报告。
