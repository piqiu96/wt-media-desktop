# WT Media Desktop（Claude Code 入口）

## 项目定位

`wt-media-desktop` 是 Tauri 2 跨平台原生桌面壳（Windows / macOS），负责窗口与托盘生命周期、受控系统桥、Local Agent Sidecar 托管及安装包交付。业务 Vue 源码在 Cloud `web/` 维护，本仓集成其构建产物。关联仓物理路径统一由 Workspace `config/repository-map.yaml` 维护。

## 常驻高频红线

1. **严禁修改控制面 `docs/`**：编码执行角色对长期 PRD / Spec 永远只读；事实变化仅记入施工单 `doc-delta` 或完工回执。
2. **禁擅自兼容与过度防御**：未经工单「兼容策略」授权，禁止私自写历史兼容、fallback 兜底或“以防万一”式防御 `if`。
3. **分级验证，免全量 TDD**：核心安全桥/Sidecar/打包逻辑保留定向测试；常规改动直接实跑验证，**禁写假 Mock 单测**。
4. **2 次补丁熔断**：同一点连修 2 次仍挂禁止打第 3 次补丁——删原复杂防御回归最直白实现，或停下退回设计。
5. **说人话 + 决策三段式**：禁黑话和套娃长句；需用户拍板时按「现状问题 → 可选方案与利弊 → ★首选推荐」输出。
6. **本仓边界**：不在本仓复制第二套 Vue 业务页或 Cloud 规则；前端禁止直接读取 Local Agent `runtime_token`，本机能力一律经受控 Rust 桥调用。

## 接单与导航

1. 先读 [AGENT-INDEX.md](AGENT-INDEX.md) 确认本仓架构约束、模块目录与验证命令。
2. **L0 快路径**（单仓小 Bug / 局部重构）：不建 CHG，直接定位修改并实跑，或按 `.ai/WORK_STATE.md` 执行（见 `DRAFT` 拒执行）。
3. **L1 / L2 变更**：按自包含施工单（`change.md`）划定的文件白名单与实现骨架实施，禁止默认全仓扫描。
