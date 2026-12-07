# Desktop 测试说明

Rust 模块单测紧随 `src-tauri/src/` 各模块维护（较长测试通过 `#[cfg(test)]` 拆为同名 `*_test.rs`）；本目录按职责组织跨脚本与打包门禁回归测试。

## 默认测试入口

在任意目录执行 `scripts/test.sh`（PR 流水线同入口，使用临时目录隔离，无需检出关联仓；依赖 Rust、Bash、Node 与 Python 3.11+）：

| 用例文件 | 覆盖内容 | 执行时机 |
| :--- | :--- | :--- |
| `op/control.test.sh` | `bin/control.sh` 权限、帮助信息、子命令分发与非法参数拒绝（不拉起客户端） | `scripts/test.sh` 默认执行 |
| `pack/release-versions.test.sh` | 版本来源提取、构建元数据生成与不一致发布输入拦截 | `scripts/test.sh` 默认执行 |
| `pack/package-release-macos.test.sh` | 通过 `--dry-run` 校验 macOS 发布目录与归档结构 | `scripts/test.sh` 默认执行 |
| `pack/desktop_environment_test.py` | `dev/test/prod` 身份隔离、Cloud 路由独立性、签名记录校验与 NSIS 卸载命名空间（本机未装 `makensis` 时显式跳过 NSIS 编译子项） | `scripts/test.sh` 默认执行 |
| `pack/windows_subsystem_test.py` | Windows GUI 子系统条件声明静态检查（保留 debug 控制台行为，macOS 可跑） | `scripts/test.sh` 默认执行 |
| `pack/windows_installer_agent_stop.ps1` | 仅终止安装路径下的受管 Agent 进程，保护同名外部进程 | Workspace Windows 发布流水线 |
| `pack/windows_installer_roundtrip.ps1` | 真实安装、覆盖重装与卸载验收（验证 Agent 停机及重装保留用户数据） | Workspace Windows 发布流水线 |

> `scripts/test.sh` 不会在本机执行真实安装包或 PowerShell 验收脚本；涉及安装器改动须在 Windows 发布流水线核对上述两项结果。新增运维入口回归放 `op/`，打包/安装器回归放 `pack/`。
