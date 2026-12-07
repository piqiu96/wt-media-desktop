# WT Media Desktop：目录地图

用于定位 Tauri 原生模块、契约锁与验证入口；架构约束见 `AGENT-INDEX.md`。

## Tauri 原生模块（`src-tauri/`）

| 位置 | 职责 | 适用任务 |
| :--- | :--- | :--- |
| `src-tauri/src/main.rs`、`bootstrap.rs` | 进程入口、启动装配与应用生命周期 | 窗口、托盘、启停退出 |
| `src-tauri/src/config.rs`、`paths.rs`、`app_paths.rs`、`state.rs`、`token.rs` | 环境配置、目录隔离解析、运行状态与单次启动 `runtime_token` | 多环境身份、端口与本机鉴权 |
| `src-tauri/src/commands/`、`dto/` | 受控 Tauri IPC 命令与前端交互载荷 | 新增/调整桌面原生接口 |
| `src-tauri/src/http/`、`preflight.rs` | Cloud 与 Local Agent 回环 HTTP 客户端、敏感流程预检 | 跨端通信、会话置换绑定 |
| `src-tauri/src/sidecar/`、`src-tauri/binaries/` | Local Agent Sidecar 启停、探活恢复与随包二进制目录 | Sidecar 托管、打包占位与哈希核验 |
| `src-tauri/src/settings.rs`、`storage.rs`、`cleanup.rs`、`diagnostic.rs` | 桌面本地设置、存储管理、缓存清理与诊断导出 | 设置页与本机维护能力 |
| `src-tauri/src/logging/` | Desktop 自身日志初始化与读取 | 桌面端日志与排障 |
| `src-tauri/src/filesystem/`、`secure_store/`、`system/`、`updater/` | 受控文件访问、系统安全凭据存储、系统信息与客户端更新 | 原生系统桥与版本升级 |
| `src-tauri/capabilities/`、`resources/`、`tauri.conf.json` | 权限声明、内置默认生产配置、CSP 与构建钩子 | 权限收敛、安全策略与打包配置 |
| `contracts.lock.json` | 消费的 Cloud 与 Local Agent 契约版本锁 | 跨仓协议升级核验 |

## 前端产物来源

Desktop Vue 业务页面维护在 `wt-media-cloud` 的 `web/src/apps/desktop/` 与 `web/src/modules/`，构建后输出至本仓 `.generated/frontend/`（具体接线以 `src-tauri/tauri.conf.json` 为准）。

## 测试与工具入口

- **常规回归**：`scripts/test.sh`（串联 Rust 工作区单测、`tests/op/` 运维脚本回归与 `tests/pack/` 打包门禁测试，详见 `tests/README.md`）。
- **打包与发布脚本**：`scripts/`（详见 `scripts/README.md`）；本地开发壳启停使用 `bin/control.sh`。

## 默认跳过目录

日常检索默认跳过：`target/`、`src-tauri/gen/`、`.generated/`、缓存、日志与 `.git/`。
