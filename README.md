# Luna-Ultra-1214

> 一个本地优先的长期记忆聊天应用。模型、推理、SQLite 记忆库和界面都在本机。

**Status: work in progress.** 当前仓库先固定模型格式、界面和构建方向；跨平台二进制构建仍在进行。模型权重不放进 Git，放在 GitHub Releases。

**Improved using Qwen.** 代码以 Apache-2.0 发布；Qwen2.5-3B-Instruct 底座及派生权重按 Qwen Research License 发布。

## UI 预览

![Luna app running on macOS](docs/app-chat-test3.png)


![Chatbox-style UI prototype](docs/ui-preview.png)

当前是静态 UI 原型；状态显示“连接已断开”表示还没接本地 API。

## 目标

```text
用户只看到聊天
模型自己决定是否需要旧记忆
SQLite 保存长期对话
界面仿 Chatbox（风格像，不复制品牌/资产）
Mac / iPhone / iPad / Android 四端统一
```

## 不是

```text
不是原生 1M 注意力模型
不是把长期记忆全部烤进权重
不是搜索工具
不是记忆管理员
```

Luna-Ultra-1214 的模型权重负责聊天、搜索决策和 Reader；SQLite/BM25 负责外部记忆。

## 架构

```text
┌──────────────────────────┐
│ Chatbox 风格前端          │
│ 会话列表 / 聊天 / 模型状态 │
└────────────┬─────────────┘
             │ local only
┌────────────▼─────────────┐
│ Rust 核心                 │
│ 搜索动作解析 / 记忆路由    │
│ SQLite + BM25            │
└────────────┬─────────────┘
             │ llama.cpp
┌────────────▼─────────────┐
│ GGUF 模型                 │
│ Q4_K_M，约 1.8GB           │
└──────────────────────────┘
```

统一推理：**llama.cpp + GGUF**。  
桌面端、Android、iPhone/iPad 使用同一模型格式；平台打包和签名由各平台工具完成。

## 最低设备要求

| 平台 | 架构 | 内存 | 系统 | 存储 |
| --- | --- | ---: | --- | ---: |
| macOS | Apple Silicon | 16GB 推荐 | macOS 13+ | 5GB 可用 |
| iPhone / iPad | Apple Silicon | 8GB | iOS 17+ | 4GB 可用 |
| Android | arm64 | 8GB | Android 11+ | 4GB 可用 |

3B Q4_K_M 模型约 1.8GB；应用安装包约 2.5GB 级。低内存设备需要真机测试。

## 开源与分发

```text
Git 仓库：源码、测试、构建脚本
GitHub Releases：GGUF 模型 + Mac app + Android APK + iOS Xcode 工程
```

GitHub Release 单文件上限按 2GB 设计；如果最终 app 超过限制，使用分卷压缩，或把模型作为独立 release asset，由应用首次启动导入。

当前还没有正式 Release。所有已构建的实验产物都在本地，不会误提交进 Git。

## iOS / iPad

[At build notes](docs/ios.md)

Xcode 工程已生成；当前机器缺完整 Xcode，未本地编译。

## Release staging

本地已准备：

```text
Mac app zip
Android APK split parts
Q4_K_M GGUF
iOS Xcode project zip
SHA256SUMS
```

详见 [docs/release.md](docs/release.md)。

## GitHub Actions

手动触发 `Build apps` workflow，传入 Release tag（默认 v0.1.0），即可在 CI 构建：

```text
macOS .app
Android aarch64 debug APK
iOS simulator build (needs a macOS runner with Xcode)
```

workflow 文件：`.github/workflows/build.yml`

## Android

[Android build notes](docs/android.md)

![Android app running](docs/android-final.png)

单 APK 约 1.9GB，包含模型；Android 14 arm64 模拟器已验证能启动并回答。

## Hidden-search memory test

已验证：旧事实不在最近 10 条对话里时，Mac app 仍能通过 SQLite/BM25 内部搜索回答。

详见 [docs/memory-search-test.md](docs/memory-search-test.md)。

## 对比测试与介绍

- [同机对比测试报告](docs/Luna-Ultra-1214-comparison-report.md)
- [项目介绍文字](docs/Luna-Ultra-1214-intro.md)
- [English introduction](docs/Luna-Ultra-1214-intro-en.md)

## 构建状态

- [x] v14 转为 GGUF
- [x] 生成 Q4_K_M GGUF（约 1.8GB）
- [x] Tauri 2 壳（macOS 已构建）
- [x] Rust llama.cpp 核心 + SQLite/BM25 初版
- [x] llama.cpp 统一推理（Q4_K_M GGUF）
- [ ] Chatbox 风格 UI 联调
- [ ] macOS build
- [x] Android debug APK（emulator 验证）
- [x] iOS/iPad Xcode 工程（已生成，未本机构建）
- [ ] GitHub Actions 自动构建

## 模型转换

转换脚本在 `scripts/convert_v14_to_gguf.sh`。转换只使用**副本**，不会修改 v14 原源码或桌面备份包。

当前本地产物：

```text
Luna-Ultra-1214-v14-Q4_K_M.gguf   ≈ 1.8GB
SHA-256:
b5cc1ffccdcec415fd35b35f493c913cdf49d3f1a65d7e0399b0f8bec83c3d2d
```

## 许可

- 本项目新增代码与训练代码：**Apache-2.0**，见 `LICENSE`。
- Qwen2.5-3B-Instruct 底座、Luna-L1-Ultra-3B 与 Luna-Ultra-1214 v14 权重，以及包含权重的安装包：**Qwen Research License Agreement**，仅非商业用途；见 `LICENSE-QWEN-RESEARCH.txt` 和 `MODEL_LICENSE.md`。商业使用需要向 Alibaba Cloud 单独申请授权。
- 底模来源：https://huggingface.co/Qwen/Qwen2.5-3B-Instruct
- 必保留署名：*Qwen is licensed under the Qwen RESEARCH LICENSE AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved.*
- 随模型/构建分发时必须附带 `LICENSE-QWEN-RESEARCH.txt` 和 `NOTICE`，并在相关文档中保留 “Improved using Qwen”。
- 许可证禁止商业用途（“非商业”限于研究或评估）；商业使用需向 Alibaba Cloud 单独申请授权，并遵守适用的出口管制与 Rules of Use。
- `llama.cpp`：MIT。
- `Tauri`：MIT / Apache-2.0。
- TimlMemBench 数据：CC BY 4.0，见 `THIRD_PARTY_NOTICES.md`。

> 代码与模型权重不是同一个许可证：仓库代码 Apache-2.0 不覆盖 Qwen 底座或包含它的权重/构建。

## 当前不宣称

```text
不宣称四端已完成
不宣称界面已经像素级复刻 Chatbox
不宣称 iOS/iPad 已签名可安装
不宣称长期记忆治理能力已经全部解决
```
