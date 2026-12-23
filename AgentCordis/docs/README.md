# CodeAgent-Cordis 文档

本仓是独立的 Rust Cordis 框架工程；宿主应用（如 CodeAgent）以依赖方式引入。

- [面向插件作者的 changelog](../CHANGELOG.md)
- [Cordis 插件指南](cordis-plugin-guide.md)
- [Rust Cordis 教程](rust-cordis-tutorial.md)
- [Rust Cordis API 参考](rust-cordis-api/index.html)
- [Cordis 已知问题和迁移跟进](cordis-followups.md)
- [原生 DLL 热更新与镜像预算](native-hot-update.md)
- [API 文档生成与可重复检查](../scripts/cordis_api_audit/README.md)

宿主接入、业务插件目录与依赖边界由宿主仓库自行维护，例如 [CodeAgent](https://atomgit.com/rit-cac/CodeAgentCore/blob/master/docs/plugin-boundaries.md)。
