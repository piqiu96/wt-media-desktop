# WT Media Desktop Agent Index

本文件定义 Desktop 仓长期架构与协作规则，不记录临时任务状态或本机绝对路径。

## 1. 职责边界

- **原生桌面壳**：负责窗口/托盘生命周期、受控 Tauri 命令桥、操作系统安全存储、Local Agent Sidecar 进程托管与跨平台安装更新。
- **跨端分工**：正式业务状态、Vue 业务源码（`web/`）与云端视频合成归 `wt-media-cloud`；浏览器自动化、Profile、Cookie 与本地文件落盘归 `wt-media-agent`。

## 2. 协作与上下文加载

- **L0 单仓小改**：直接定位原生模块修改并运行对应测试，不自动建 CHG；若存在 `.ai/WORK_STATE.md` 按交接指令执行。
- **L1 / L2 变更**：以 Workspace `delivery/active/<CHG>/change.md` 确定的范围与引用文档为准，完成后按交付规则回写 `change.md`。涉及跨仓契约或职责变更先回 Workspace 定稿。
- **按需加载**：先用 `DIRECTORY_MAP.md` 定位 Rust 模块与验证入口，再读直接依赖与测试；禁止默认全仓扫描或遍历 `target/`、`src-tauri/gen/` 等构建/生成目录。

## 3. 本仓工程约束

- **单一业务前端**：消费 Cloud `web/` 构建出的前端产物（`.generated/frontend/`），不在本仓维护业务前端源码或 `package.json`。
- **安全桥与凭据隔离**：Vue 通过受控 Tauri 命令访问本机能力；每次启动生成的 Local Agent `runtime_token` 由 Rust 层私有持有并注入回环请求，不暴露给前端页面。敏感凭据使用系统级安全存储（`secure_store/`）。
- **IPC 契约一致性**：Tauri 命令名、`serde` 载荷结构与 `capabilities/` 权限声明共同构成前后端接口，改动时必须同步核对 Cloud `web/src/apps/desktop/` 调用方与 `contracts.lock.json`。
- **受控文件与日志边界**：本机文件打开、清理与目录选择限定在受控白名单范围，拒绝页面传入任意系统路径；文件下载落盘由 Local Agent 执行。Desktop 只写自身日志，不全量转存 Agent 输出。

## 4. 修改与验证

- 最小范围验证优先（`cargo test` 或对应 `tests/op/`、`tests/pack/` 套件），不默认触发全平台重型打包，不手改生成产物，不覆盖他人工作区改动。
- 涉及 Sidecar 集成、安装打包或自动更新改动时，必须记录组件版本与哈希，明确覆盖 **Windows x64、macOS Intel、macOS Apple Silicon** 三平台产物接线，且应用重装/升级严禁覆盖或清空用户数据目录。
