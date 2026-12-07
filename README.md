# wt-media-desktop

WT Media 跨平台原生桌面客户端（Tauri 2 / Rust），负责窗口与托盘生命周期、受控原生能力桥、Local Agent Sidecar 托管，以及 Windows x64、macOS Intel、macOS Apple Silicon 安装包交付。

本仓不包含 Node 前端工程（无 `package.json` 或 `src/`），业务 Vue 页面由关联 `wt-media-cloud/web` 构建并注入 `.generated/frontend/`。

## 核心目录

| 路径 | 说明 |
| :--- | :--- |
| `src-tauri/src/` | Rust 原生壳源码（按职责拆分模块，详见 `DIRECTORY_MAP.md`） |
| `src-tauri/resources/desktop.production.toml` | 编译内置的生产环境兜底配置 |
| `src-tauri/binaries/` | 打包阶段挂载的 Local Agent 等 Sidecar 二进制目录 |
| `src-tauri/capabilities/` | Tauri 命令权限白名单声明 |
| `contracts.lock.json` | 消费的 Cloud-Agent 与 Local Agent 契约版本锁 |

## 安全与控制边界

- 前端页面无法直接读取 Local Agent 运行 token：仅通过 `get_public_config` 获取非敏感运行信息（`cloud_base_url`、`local_agent_port`、`environment`），所有 Sidecar 请求均经 Rust 桥代理并自动附带单次启动 `runtime_token`。
- 会话绑定命令（如 `local_agent_bind_session`）接收一次性短期票据，敏感凭据保留在原生层与 Local Agent 边界内，不进入前端状态树。
- 受管 Local Agent 仅监听数字回环地址（启动阶段不做反向 DNS 解析）。

## 环境身份与本地目录隔离

桌面应用身份 `environment`（`dev / test / prod`，构建期由 `WT_MEDIA_DESKTOP_ENVIRONMENT` 固化对应 Bundle ID、应用名与角标图标）与目标云端 `[cloud].cloud_env`（`dev / test / pre / prod`）相互独立。Desktop 启动 Sidecar 时同步透传 `WT_MEDIA_ENV`、Cloud 地址、`WT_MEDIA_CLOUD_ENV` 及隔离后的数据/日志路径（开发/测试卸载绝不清理正式目录）：

| 环境 | Bundle ID | macOS 数据 / 日志目录（`Application Support` & `Logs`） | Windows 目录（`%LOCALAPPDATA%`） |
| :--- | :--- | :--- | :--- |
| `dev` | `com.wtmedia.desktop.dev` | `WTMedia/Dev/{Desktop,Agent}` | `WTMedia/Dev/{Desktop,Agent}` |
| `test` | `com.wtmedia.desktop.test` | `WTMedia/Test/{Desktop,Agent}` | `WTMedia/Test/{Desktop,Agent}` |
| `prod` | `com.wtmedia.desktop` | `WTMedia/{Desktop,Agent}` | `WTMedia/{Desktop,Agent}` |

## 本地验证与多环境构建

常规验证（若 `src-tauri/binaries/` 尚无真实 Sidecar，`scripts/test.sh` 会自动写入编译占位文件）：

```bash
scripts/test.sh        # 运行 cargo test 及 tests/{op,pack} 回归套件
bin/control.sh status  # 检查本地开发壳进程存活与前端开发服务就绪状态
```

按环境构建客户端或安装包（Windows 将 `--bundles app` 改为 `--bundles nsis`）：

```bash
# 开发调试窗口（DEV 图标与独立数据目录）
python3 scripts/build-desktop-environment.py --environment dev --profile debug --dev

# 开发自包含安装包（内置 Sidecar，不依赖前端开发服务器）
python3 scripts/build-desktop-environment.py --environment dev --profile debug --bundles app,dmg

# 测试安装包（release 编译 + TEST 身份）
python3 scripts/build-desktop-environment.py --environment test --bundles app

# 正式发布包（强制 stable + release + prod 门禁，禁止外部 Python 回退）
python3 scripts/build-desktop-environment.py --environment prod --bundles app
```

> **macOS 打包注意**：构建脚本会在 Tauri 签名后执行内嵌 Agent 签名修复、更新最终 SHA-256 记录并重签外层 `.app`，再由此生成 `.dmg`；禁止直接分发未经收尾的裸 `cargo tauri build` 产物。修改 `src-tauri/icons/` 矢量源后通过 `node scripts/generate-environment-icons.mjs` 重新生成图标。
