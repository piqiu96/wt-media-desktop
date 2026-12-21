# WT Media Desktop Agent Index

本文件定义 Desktop 仓长期架构约束、模块级目录地图与验证入口，不记录临时任务状态或本机绝对路径。

## 1. 职责边界

- **原生桌面壳**：负责窗口/托盘生命周期、受控 Tauri 命令桥、操作系统安全存储、Local Agent Sidecar 托管与跨平台安装更新。
- **跨端分工**：正式业务状态、Vue 业务源码（`web/`）与视频合成归 `wt-media-cloud`；浏览器自动化、Profile、Cookie 与文件落盘归 `wt-media-agent`。

## 2. 本仓工程约束

- **单一业务前端**：只消费 Cloud `web/` 构建出的产物（`.generated/frontend/`），不在本仓维护业务前端源码或 `package.json`。
- **安全桥与凭据隔离**：Vue 仅通过受控 Tauri 命令访问本机能力；每次启动生成的 Local Agent `runtime_token` 由 Rust 私有持有并注入回环请求，严禁暴露给前端；敏感凭据走 `secure_store/`。
- **IPC 契约一致性**：Tauri 命令名、载荷结构与 `capabilities/` 权限声明共同构成接口，改动时同步核对 Cloud `web/src/apps/desktop/` 调用方与 `contracts.lock.json`。
- **文件与升级保护**：本机文件打开/清理限定在受控白名单路径，拒绝前端传入任意系统路径；重装/升级严禁覆盖或清空用户数据目录；Sidecar/打包改动须覆盖 Windows x64、macOS Intel、macOS Apple Silicon 三平台接线。

## 3. 模块目录地图

| 目录 | 职责 |
| :--- | :--- |
| `src-tauri/src/`（入口与状态模块） | 窗口/托盘生命周期、多环境目录隔离、配置、设置、诊断、日志与 `runtime_token` |
| `src-tauri/src/commands/`、`dto/` | 受控 Tauri IPC 命令与前后端载荷 |
| `src-tauri/src/http/`、`sidecar/`、`binaries/` | Cloud/Agent 回环客户端、Sidecar 托管与随包二进制目录 |
| `src-tauri/src/filesystem/`、`secure_store/`、`system/`、`updater/` | 受控文件桥、系统安全存储、系统信息与更新器 |
| `src-tauri/capabilities/`、`resources/`、`tauri.conf.json` | 权限声明、默认生产配置、CSP 与构建钩子 |
| `contracts.lock.json`、`.generated/frontend/` | 跨仓契约版本锁与只读前端构建产物 |

## 4. 验证入口与默认跳过目录

- **常规验证**：`cargo test` 或 `scripts/test.sh`（覆盖 Rust 单测、`tests/op/` 与 `tests/pack/`）；不默认触发全平台重型打包，不手改 `.generated/` 产物。
- **本地启停**：`bin/control.sh`。
- **默认跳过目录**：`target/`、`src-tauri/gen/`、`.generated/`、缓存、日志、`.git/`。
