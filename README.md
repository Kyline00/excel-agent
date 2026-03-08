# Excel AI Agent（Excel AI 助手）

AI 驱动的 Excel 自动化桌面应用，面向企业财务场景：自然语言指令驱动读写 Excel，支持审计、备份与安全策略。

---

## 功能概览

- **自然语言操作 Excel**：选择文件后输入指令（如「在 Sheet1 的 D 列汇总金额」「给表头加粗」），由 Agent 调用工具完成并返回结果。
- **20+ Excel 工具**：读取、写入、公式、格式、筛选排序、图表、透视表、工作表与模板等。
- **多轮对话与上下文**：支持多轮对话，Agent 可沿用上一轮的工作表与上下文摘要。
- **安全与审计**：PII 脱敏、RBAC、PBKDF2 密码哈希、SQLite 审计日志、文件版本与一键回滚。
- **财务模板**：月末结账、预算差异、应付账龄、现金流量、固定资产折旧等提示词模板。

---

## 技术栈

| 层级     | 技术 |
|----------|------|
| 前端     | React 18、TypeScript、Vite 5、Tailwind CSS 3 |
| 桌面壳   | Tauri 2（Rust） |
| Excel 引擎 | umya-spreadsheet（Rust） |
| LLM      | 阿里云通义千问（Qwen）API |
| 数据与安全 | SQLite（rusqlite）、PBKDF2、PII 脱敏 |

---

## 环境要求

- **Node.js** 18+
- **Rust** 1.70+（建议通过 [rustup](https://rustup.rs/) 安装）
- **Tauri 2**（通过 `npm install` 安装 `@tauri-apps/cli`）

---

## 快速开始

### 安装与运行

```bash
# 克隆仓库后进入项目目录
cd excel-agent

# 安装前端依赖
npm install

# 开发模式（Vite 热重载 + Tauri 窗口）
npm run tauri dev
```

也可使用项目自带脚本（会检查 Node/Rust、自动安装依赖并生成图标）：

- Windows PowerShell: `.\run.ps1`
- Windows CMD: `run.bat`

### 配置 API Key

1. 启动应用后点击顶部「设置」。
2. 填入**通义千问 API Key**（从 [阿里云 DashScope](https://dashscope.aliyun.com/) 获取）。
3. 选择模型：`qwen-max`（质量优先）或 `qwen-plus`（速度优先）。

### 打包为 exe

```bash
npm run build
npx tauri build
```

生成的 exe 位于：`src-tauri/target/release/excel-ai-agent.exe`。运行需系统已安装 WebView2（Windows 10/11 通常已带）。

---

## 项目结构

```
excel-agent/
├── index.html              # HTML 入口，挂载 /src/main.tsx
├── package.json            # 前端依赖与脚本（dev / build / tauri）
├── vite.config.ts          # Vite 配置（端口 1420、忽略 src-tauri）
├── tailwind.config.js      # Tailwind CSS
├── tsconfig.json           # 前端 TypeScript
├── tsconfig.node.json      # Vite/Node 用 TS 配置
├── postcss.config.js       # PostCSS（Tailwind）
├── run.ps1 / run.bat       # 一键开发运行脚本
│
├── src/                    # 前端（React + TypeScript）
│   ├── main.tsx            # React 入口
│   ├── App.tsx             # 根组件：状态、设置拉取、MainLayout
│   ├── components/         # 主布局、文件/对话/日志面板、设置/审计/模板弹窗
│   ├── lib/invoke.ts       # 所有 Tauri invoke 封装
│   ├── types/index.ts      # AgentStep、SheetPreview、AppSettings 等类型
│   └── styles/index.css    # 全局与 Tailwind 样式
│
├── public/                 # 静态资源
├── scripts/                # 脚本（如 gen-icon.cjs 生成应用图标）
│
└── src-tauri/              # Tauri 后端（Rust）
    ├── Cargo.toml          # Rust 依赖
    ├── tauri.conf.json     # 窗口、插件、构建配置
    ├── build.rs            # Tauri 构建脚本
    ├── capabilities/       # 权限（dialog、fs 等）
    ├── icons/              # 应用图标
    └── src/
        ├── main.rs         # 二进制入口，调用 lib::run()
        ├── lib.rs          # 命令注册、AppState、run()
        ├── api/            # Qwen 客户端、提示词构建（含多轮上下文）
        ├── agent/          # ReAct 循环、工具调用、Guardrails、上下文摘要
        ├── tools/          # 工具注册与实现（读/写/格式/图表/数据/工作表/模板 + explain_understanding）
        ├── excel/          # 文件管理、备份、回滚
        ├── security/       # RBAC、审计、PII 脱敏
        ├── storage/        # 最近文件（SQLite）
        └── finance/        # 财务模板与术语表
```

---

## 主要模块说明

### 前端

- **MainLayout**：三栏布局（文件 | 对话 | 日志·预览），顶栏切换视图，集成设置/审计/模板弹窗。
- **FilePanel**：打开文件（系统对话框）、最近文件列表、选中后预览表头与行。
- **ChatPanel**：输入指令、发送后执行 Agent、展示回复与步骤；支持 Markdown 表格渲染与多轮对话上下文。
- **LogPanel**：操作步骤列表、数据预览（可切换 sheet）、文件回滚。
- **invoke.ts**：统一封装 `execute_instruction`、`read_excel_preview`、`rollback_file`、`get_audit_logs`、`get_finance_prompts`、设置与最近文件等 Tauri 命令。

### 后端

- **execute_instruction**：备份 → 创建 Agent 与工具注册表 → 执行 ReAct 循环 → 写审计日志 → 返回步骤与结果。
- **Agent**：基于 Qwen 的 tool calling；每步校验 Guardrails；支持上下文摘要与多轮沿用工作表。
- **工具**：read_sheet_data / summarize_data / compare_sheets、write_cell_value / write_range_data / insert_formula、格式/图表/筛选排序/工作表/模板等；explain_understanding 为仅返回理解说明的伪工具。
- **安全**：Guardrails 限制危险操作；审计日志；PII 脱敏；RBAC（admin/finance_manager/finance_staff）。

---

## 数据流简述

1. **打开文件**：FilePanel 选文件 → `record_file_open` → `read_excel_preview` → 更新当前文件与预览。
2. **执行指令**：ChatPanel 发送 → `execute_instruction`（含对话历史与上下文）→ Agent 循环调用工具 → 返回步骤与最终回复 → 前端刷新预览与消息。
3. **设置**：`get_app_settings` / `save_app_settings` 读写本地 `settings.json`（路径由 Tauri 应用数据目录决定）。

---

## 脚本说明

| 命令 | 说明 |
|------|------|
| `npm run dev` | 仅启动 Vite（端口 1420），不启动 Tauri |
| `npm run build` | 编译前端（tsc + vite build）到 dist/ |
| `npm run tauri dev` | 开发模式：先 dev 再启动 Tauri 窗口 |
| `npx tauri build` | 打包生产 exe（会先执行 npm run build） |

---

## 许可证与仓库

- 仓库：[https://github.com/Kyline00/excel-agent](https://github.com/Kyline00/excel-agent)
- 本项目为 Excel AI 助手（excel-agent-improved）的完整实现，供学习与企业内部使用。
