## 许可证 · License

[![CC BY-NC-SA 4.0](docs/cc-by-nc-sa-4.0-88x31.png)](https://creativecommons.org/licenses/by-nc-sa/4.0/deed.zh-hans)

**本项目采用 [知识共享 署名—非商业性使用—相同方式共享 4.0 国际许可协议（CC BY-NC-SA 4.0）](https://creativecommons.org/licenses/by-nc-sa/4.0/legalcode.txt) 授权。**

- 协议说明（中文）：<https://creativecommons.org/licenses/by-nc-sa/4.0/deed.zh-hans>
- 协议全文（法律文本）：<https://creativecommons.org/licenses/by-nc-sa/4.0/legalcode.txt>
- 仓库内 [LICENSE](LICENSE) 文件为协议全文副本
- **署名（BY）**——使用时必须注明原作者，并附本协议链接
- **非商业性使用（NC）**——不得主要用于商业目的或获取货币报酬
- **相同方式共享（SA）**——改编、转换后的衍生作品须采用同一协议发布

第三方组件（Seppia 引擎、Strata、aria2、Tauri、React、Vite、NSIS、Hugging Face 各模型仓库等，见文末「致谢与第三方组件」）保留其各自的许可证与条款，不因本协议而改变。

---

# Seppia 桌面启动器（Seppia-win-desktop）

> 本地 **Seppia** 推理引擎的图形化启动器 / 监控台 / 模型管理器。
> Tauri 2（Rust）+ React 19 + TypeScript，冷静工业风界面，简体中文 / 繁體中文 / English 三语（默认简体中文）。
> English version: [README.en.md](README.en.md)

![平台](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-1f6feb)
![Tauri](https://img.shields.io/badge/Tauri-2-orange)
![React](https://img.shields.io/badge/React-19-61dafb)
![Rust](https://img.shields.io/badge/Rust-edition%202021-b7410e)
![引擎](https://img.shields.io/badge/Seppia-v0.5.0-22c55e)

## 界面一览

| 仪表盘（实时监控 + 当前状态） | 引擎（全参数面板） |
| :---: | :---: |
| ![仪表盘](docs/screenshots/01-dashboard.png) | ![引擎](docs/screenshots/02-engine.png) |

| 智能推荐（硬件识别 → 两挡 × 两家族） | 下载（一键拉取，实时进度） |
| :---: | :---: |
| ![智能推荐](docs/screenshots/03-recommendations.png) | ![下载](docs/screenshots/04-downloads-progress.png) |

| 控制台（统一日志流） | 设置（三语 / 主题 / 自启 / 镜像） |
| :---: | :---: |
| ![控制台](docs/screenshots/05-console.png) | ![设置](docs/screenshots/06-settings.png) |


## 功能特性

- **冷静工业风界面**：石墨底 + 安全橙单强调色、工程网格背景、方形状态灯、制图角标；深色 / 浅色双主题；默认简体中文，可切繁體中文 / English。
- **实时遥测仪表盘**：GPU 利用率 / 显存 / 温度 / 功耗、CPU / 内存、解码速度（tok/s）、KV 上下文占用、请求队列——优先读引擎自身 `GET /v1/stats`；引擎未运行时自动回退 `nvidia-smi` + `sysinfo`。顶部"当前状态"横幅实时显示模型在做什么（加载中 / 生成中 / 就绪·空闲 / 已停止 / 错误），生成中同步显示实时速度估算。
- **智能推荐**：启动即扫描硬件（GPU 显存 / 内存 / 磁盘 / CPU），按显存模型自动推荐——**均衡**（512K 上下文，≤75% 显存预算）与**极限能跑**（1M 上下文，≤92% 预算）两挡，各配**去拒绝**（abliterated）与**标准**（standard）两个家族，共 4 张推荐卡；小显存机器自动降档，放不下时明确提示。
- **一键全自动下载**：从 Hugging Face 拉取（`huggingface.co` 直连为主 + `hf-mirror.com` 镜像备份，同一任务双源自动回退）；aria2c 通过 JSON-RPC 控制（独立端口 16810 + 持久 token，**安装包内置 aria2c**，与本机其它 aria2 实例互不干扰），多线程、断点续传、已装文件自动跳过；队列清空后自动优雅退出 aria2，程序退出兜底清理，不残留后台进程；应用模型时自动补齐 DFlash2 草稿模型与视觉 mmproj。原始下载（引擎包、更新包）统一放在 `<安装目录>\cache\`。
- **引擎全参数管理**：seppia.exe 启动 / 停止 / 重启 + `/health` 健康探测；暴露 `--ctx`、`--vram-budget`、`--max-queue`、KV 量化、MoE host 分配、embed-host、drafter、vision、附加参数等全部 serve 参数；满血 1M / 日用 512K / 轻量三档预设；所有路径字段均可用原生对话框点选；启动失败即时横幅 + 日志落盘。
- **系统托盘 + 单实例 + 开机自启**：托盘常驻（显示 / 退出），重复启动唤起既有窗口；开机自启写 HKCU Run（默认关，设置页开关）。
- **引擎自部署**：下载页自动检测 `engine\seppia.exe`，缺失时一键下载引擎压缩包（GitHub Release 直连 + ghfast 镜像自动回退），完成后**自动解压**——扫描压缩包定位 `seppia.exe` 所在层级，将该层级全部文件解入 `engine\`，引擎包内部结构变化也能自适应。
- **配置持久化**：`config.json` 自动生成在**安装目录**（与程序同目录；语言 / 默认视图 / 自启 / 镜像开关 / 安装根目录 / 引擎参数），不使用 %APPDATA%；无任何机器特定硬编码路径。
- **中文 NSIS 安装器**：简体中文安装向导，包含许可协议页（CC BY-NC-SA 4.0 全文）与第三方开源组件致谢页，可选安装路径，当前用户安装（无需管理员）。

## 智能推荐 how-it-works

`src-tauri/src/catalog.rs` 内置声明式模型目录（数据实测自 Hugging Face API），推荐算法：

```
显存需求(量化档, ctx) = shard1 权重GB + 24GB × (ctx / 1M)   ← KV fp8 实测锚点
                        + 2.5GB                              ← DFlash2 + mmproj + CUDA 开销
均衡挡 = 质量最高且 需求 ≤ 75% × 显存总量（ctx 512K）
极限挡 = 质量最高且 需求 ≤ 92% × 显存总量（ctx 1M）
```

| 家族 | Hugging Face 仓库 | 量化阶梯（实测体积） |
|---|---|---|
| 去拒绝 | `SC117/Qwen4-35B-A3B-abliterated-UD-GGUF` | UD-IQ2_XS 24.5G → UD-Q8_K_XL 62.3G（9 档） |
| 标准 | `unsloth/Qwen4-35B-A3B-GGUF` | 同上 + Q8_0 / BF16 |
| 草稿加速 | `RadixArk/Qwen4-35B-A3B-Dflash2` | 790 MB（自动附带） |

n-gram 表（shard2）由引擎从主机内存流式读取、不占显存（Seppia 设计），因此显存估算只计 shard1 权重 + KV。要在本机新增模型档位：向 `UNCENSORED` / `STANDARD` 数组加一条 `QuantEntry` 即可。

## 架构

```
┌─ frontend/  React 19 + Vite 6 + TypeScript
│   src/app      壳层（hash 路由 / 主题 / 语言 / 遥测轮询）
│   src/screens  仪表盘 · 引擎 · 下载 · 控制台 · 设置 · 首取向导
│   src/lib      api.ts（Tauri invoke 桥）· i18n · store · 设计令牌
│   src/components  ui 原语 + PathInput（原生路径对话框）
│
└─ src-tauri/  Rust（Tauri 2）
    main.rs      托盘 · 单实例 · 命令注册
    catalog.rs   硬件扫描 + 模型目录 + 两挡推荐 + 应用/下载编排
    monitor.rs   遥测（/v1/stats → nvidia-smi/sysinfo 回退）
    engine.rs    seppia.exe 进程控制 + /health
    downloads.rs aria2c JSON-RPC 管理器
    config.rs    配置持久化 + 自启注册表
    state.rs     托管状态
```

端口约定：

| 端口 | 用途 |
|---|---|
| 8003 | Seppia 引擎（OpenAI 兼容 `/v1`，默认） |
| 16810 | aria2c JSON-RPC（本程序专用，避免与常见 6800/6810 冲突） |
| 1420 | Vite 开发服务器（仅开发模式） |

## 构建与运行

前置：Windows 10/11 x64、[Rust](https://rustup.rs)（stable，MSVC）、Node.js ≥ 20、WebView2 Runtime；引擎本体（seppia.exe）不在本仓库内——可通过程序下载页一键下载并自动解压，或手动部署到 `<安装根目录>\engine\`。

```bash
# 开发模式（两个终端）
cd frontend
npm install
npm run dev            # vite http://localhost:1420
cd ../src-tauri
cargo tauri dev        # 或 npx tauri dev

# 一键生产构建（输出 build\bin\seppia-desktop.exe，编译缓存 build\target）
build\build.bat

# 或手动：
cd frontend && npm run build
cd ../src-tauri
cargo build --release  # → build\target\release\seppia-desktop.exe
```

中文 NSIS 安装包（输出 `installer\Seppia-win-desktop_v0.1b_x64-setup.exe`）：

```bash
installer\build-installer.bat
```

安装器向导：欢迎 → **许可协议（CC BY-NC-SA 4.0 全文）** → **第三方开源组件致谢** → **安装路径选择** → 安装 → 完成；简体中文界面，当前用户安装（无需管理员权限）。

安装后目录约定（安装根目录可在设置中更改）：

```
<安装根目录>\
├── engine\           # seppia.exe + CUDA 运行库（另行部署或自动拉取）
├── models\
│   ├── <家族>\<量化档>\*.gguf
│   └── DFlash2\      # 草稿加速模型
└── （配置 config.json 与程序同目录）
```

## 已知边界与路线

当前版本（v0.1b Beta）已实测：遥测 / 推荐 / 下载 / 引擎启停 / 引擎下载与自适应解压 / 路径选择 / 托盘 / 自启 / 实时速度估算 / NSIS 安装包（自动中英文，内置 aria2c）。进行中：

- 启动器自更新（GitHub Release latest 比对 + SHA256；引擎的下载/解压链路已就绪，向启动器自身移植）
- 崩溃弹窗询问重启 / 退出
- 控制台接入引擎真实日志流（`/v1/logs`）
- 首取向导补 apikey 字段
- 应用图标为占位（品牌图标待定稿）

## 致谢与第三方组件

本项目使用与引用的开源项目（各保留其许可证）：

| 组件 | 用途 | 仓库 |
|---|---|---|
| Seppia | 推理引擎（C++20 + CUDA，单卡百万上下文） | <https://github.com/sfumato-ai/seppia> |
| Strata | 界面设计基线（设计令牌 / 组件 kit / 图标 / 字体），MIT | <https://github.com/Niko1221/Strata> |
| aria2 | 多线程下载器（JSON-RPC 控制） | <https://github.com/aria2/aria2> |
| Tauri | 桌面应用框架，MIT / Apache-2.0 | <https://github.com/tauri-apps/tauri> |
| React | UI 框架，MIT | <https://github.com/facebook/react> |
| Vite | 构建工具，MIT | <https://github.com/vitejs/vite> |
| NSIS | 安装器，Zlib | <https://github.com/kichik/nsis> |
| Qwen4-35B-A3B 去拒绝 | 模型仓库（Hugging Face） | <https://huggingface.co/SC117/Qwen4-35B-A3B-abliterated-UD-GGUF> |
| Qwen4-35B-A3B 标准 | 模型仓库（Hugging Face） | <https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF> |
| Qwen4-35B-A3B DFlash2 | 草稿加速模型（Hugging Face） | <https://huggingface.co/RadixArk/Qwen4-35B-A3B-Dflash2> |

## 许可证

见文件顶部「许可证 · License」区块（CC BY-NC-SA 4.0，Copyright (c) 2026 Seppia-win-desktop contributors）。
