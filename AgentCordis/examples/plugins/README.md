# Cordis 插件示例

```text
examples/plugins/
├── cordis-plugin/           # 普通 Rust library 插件，子目录 contracts/ 是独立的契约 crate
└── cordis-hotplug/          # 同一 HTTP 进程内切换插件版本的在线换版示例
```

命令均从仓库根目录运行。Loader 的编译、替换和失败回退验证见 [cordis-loader README](../../crates/cordis-loader/README.md)，在线换版的操作步骤见 [cordis-hotplug README](cordis-hotplug/README.md)。
