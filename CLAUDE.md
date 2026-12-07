# WT Media Desktop（Claude Code 入口）

## 项目定位

`wt-media-desktop` 是 Tauri 2 跨平台原生桌面壳（Windows / macOS），负责窗口与托盘生命周期、受控系统桥、Local Agent Sidecar 托管及安装包交付。业务 Vue 页面源码在 Cloud `web/` 维护，本仓集成其构建产物。

## 关联工程

物理路径统一由 Workspace `config/repository-map.yaml` 维护：
- `wt-media-cloud`：业务事实中心、HTTP API、Desktop Vue 业务源码及云端发现/合成能力。
- `wt-media-agent`：运营电脑上的浏览器、Profile、Cookie、代理与本地文件受控执行。
- `wt-media-workspace`：产品、架构、跨仓契约、规范与交付控制面（不作为运行依赖）。

## 接单与导航

1. 先读 [AGENT-INDEX.md](AGENT-INDEX.md) 确认本仓架构与验证约束；位置不明时查 [DIRECTORY_MAP.md](DIRECTORY_MAP.md)。
2. **L0 快路径**（单仓小 Bug、局部重构）：不建 CHG，直接定位代码并跑最小单测；或按 `.ai/WORK_STATE.md` 执行。
3. **L1 / L2 变更**：按关联 `delivery/active/<CHG>/change.md` 划定的 Desktop 范围实施，禁止默认全仓扫描。

## 核心红线

- 不在本仓复制第二套业务 Vue 页面或 Cloud 业务规则，也不直接连接 Cloud MySQL。
- 前端页面禁止直接读取 Local Agent 运行 token；本机能力一律经受控 Rust 桥调用。
- 涉及跨仓契约、系统架构或变更扩围时，先回 Workspace 更新共同定义。
