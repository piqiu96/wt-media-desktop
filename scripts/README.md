# Desktop 脚本索引

本目录维护客户端构建、签名、版本门禁与测试入口脚本；本地开发壳启停统一在 [`../bin/control.sh`](../bin/control.sh)，运行端口等参数以配置文件为准。

## 现有脚本分类

| 类别 | 用途 | 脚本 |
| :--- | :--- | :--- |
| 进程控制 | 本地开发壳启停与状态探活 | [`../bin/control.sh`](../bin/control.sh) |
| 构建与打包 | Sidecar 准备、配置暂存、多环境构建、macOS 签名修复与封包、版本写入 | `build-desktop-environment.py`、`prepare-release-inputs.sh`、`prepare-release-sidecar.sh`、`stage-release-config.sh`、`repair-macos-signing.sh`、`build-release-macos.sh`、`package-release-macos.sh`、`release-versions.sh`、`dev/desktop_version.py`、`generate-environment-icons.mjs` |
| 验证检查 | 常规回归测试、版本门禁与 macOS 发布包校验 | `test.sh`、`release-versions.sh`、`package-release-macos.sh`、`verify-release-macos.sh` |

## 新增脚本与测试放置规则

- 新增开发辅助脚本放 `scripts/dev/`；新增交付制品校验工具放 `scripts/verify/`；进程启停只放 `bin/`（既有根目录平铺脚本保持原路径）。
- 新增脚本回归或打包验收测试放入 `tests/op/` 或 `tests/pack/`（详见 [`../tests/README.md`](../tests/README.md)）；Rust 单元测试紧随各自源码模块。

## 构建输入模式

- **源码联调与全量构建**：默认调用 Workspace `scripts/build-desktop-frontend.sh` 编译关联 Cloud `web/` 前端，并从关联 Agent 仓（可通过 `WT_MEDIA_AGENT_SOURCE_DIR` 指定）构建原生 Sidecar、暂存其 `config_online/`。
- **预构建制品封包（`WT_MEDIA_RELEASE_PREBUILT=1`）**：跳过源码重编译，直接校验预构建 Sidecar 二进制哈希清单、已盖章前端产物与暂存配置（macOS 版本门禁与配置暂存仍会读取关联仓版本与配置源，见 `release-versions.sh` 与 `stage-release-config.sh`）。
