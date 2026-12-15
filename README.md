# Luna-1215

> 本地 3B 聊天模型 + 隐藏长期记忆 + macOS App
> 仓库历史名：`Luna-Ultra-1214`；当前模型与 App 版本：**Luna-1215**

Luna-1215 是一个本地优先的 3B 中文聊天模型。它不依赖原生长上下文窗口，而是自己判断什么时候需要旧记忆，在用户看不到的情况下查询 SQLite/FTS5，再回答。

这也意味着它有明确的取舍：**记忆能力比同规模通用模型强，日常聊天的自然度不如 Qwen2.5-3B/7B 原始底座。**

## 状态

```text
模型：Luna-1215，3B，Q4_K_M GGUF，约 1.8GB
macOS：已构建并验证，Apple Silicon 原生运行
Android：代码路径存在；v0.2.0 Release 尚未提供重新构建的 Android 包
iPhone / iPad：Xcode 工程存在，当前未用 Luna-1215 重新构建
```

## 特性

- 本地 llama.cpp + GGUF，不联网
- 模型先判断是否需要记忆检索，必要时输出隐藏搜索
- SQLite + FTS5 持久索引，索引不放在内存里每次重建
- 对用户隐藏 `<search>` 标签
- 1,000,000 条外部记忆记录压力测试
- 身份、简单算术、普通聊天、最近上下文分别处理
- 输出校验：拒绝原样复读和无依据的“你刚才说……”
- 原生上下文上限 32,768；**不是原生 1M token 上下文模型**

## 架构

```text
Chatbox 风格前端（Tauri 2）
        │
Rust 核心
 ├─ 最近对话 / 会话第一条消息 / 上下文判定
 ├─ 模型输出校验
 ├─ 搜索动作解析
 ├─ SQLite docs
 └─ SQLite FTS5（持久 BM25 检索）
        │
llama.cpp + GGUF
        │
Luna-1215-Q4_K_M.gguf
```

外部记忆流程：

```text
用户发言
  → 模型判断是否需要旧记忆
  → 需要时生成搜索词
  → FTS5 从 SQLite 持久索引检索
  → Reader 只根据检索片段回答
  → 最终回复不暴露搜索过程
```

## 实测

测试机：Apple M5 Pro，64GB；单机结果，不代表所有设备。

### 日常聊天

20 条通用中文问题，同一中性 system prompt，Qwen2.5-7B 做 1–5 分评审：

```text
Qwen2.5-3B-Instruct    4.45
Qwen2.5-7B-Instruct    4.30
Hermes-4-14B           4.10
Luna-1215              3.75
v14                    1.40
```

Hermes-4-14B 的 20 条输出都带 `<|im_end|>`/`<think>` 标签；评审未给这些标签扣分。这个表不是人工评审，也不能代表长对话。

### 40 题记忆 QA

同一组 TimlMemBench 中文记忆题，把 memory items 直接放入 prompt，不经过外部检索：

```text
v14                    F1 0.520，22/40
Luna-1215              F1 0.485，21/40
Qwen2.5-7B-Instruct    F1 0.400，10/40
Qwen2.5-3B-Instruct    F1 0.343，4/40
Hermes-4-14B           F1 0.277，3/40
```

### 长期记忆检索

官方 BM25 引擎：

```text
100,000 条记录：top1 20/20，重启后 20/20，p50 约 443ms
1,000,000 条记录：top1 20/20，重启后 20/20，p50 约 4.9s
1,000,000 条数据库：约 6.09GB
```

当前 App 使用的 FTS5 持久索引：

```text
1,000,000 条记录：top1 20/20，数据库约 616MB，查询 p50 约 1.3s
```

`1,000,000` 是**记录条数**，不是 token 数。按合成语料平均约 62.7 tokens/记录估算，1M tokens 约等于 16k 条记录；100k 条记录约等于 627 万 tokens。

完整过程和口径见 [对比测评](docs/Luna-Ultra-1214-comparison-report.md)。

## 不是

```text
不是原生 1M token 上下文模型
不是把长期记忆全部烤进权重
不是通用搜索工具
不是聊天能力与 Qwen2.5-3B 完全一致的模型
```

## 已知限制

- 日常聊天自然度比 Qwen2.5-3B/7B 低，短句、模糊输入时仍可能复读或接不上。
- 输出校验是工程兜底，不是根治。
- 1M 指的是外部记忆记录数，不是原生上下文 token 数。
- 40 题规模偏小；评审模型是本地 Qwen2.5-7B 之一，存在评审偏差。
- Android / iOS 还没有用 Luna-1215 重新构建。
- 小模型的时间状态、冲突记忆、多证据任务仍没有完全解决。

## macOS App

已构建的 App：

```text
/Applications/Luna-1215.app
```

模型已内置于 App；`Luna-1215-Q4_K_M.gguf` 也可以单独加载。

## 构建

```bash
pnpm install
pnpm tauri build --bundles app
```

详见 [构建说明](docs/build.md) 和 [架构](docs/architecture.md)。

## 许可证

- 本项目新增代码与训练代码：**Apache-2.0**，见 `LICENSE`。
- Qwen2.5-3B-Instruct 底座、Luna-L1-Ultra-3B 与 Luna-1215 权重，以及包含权重的安装包：**Qwen Research License Agreement**，仅非商业用途；见 `LICENSE-QWEN-RESEARCH.txt` 和 `MODEL_LICENSE.md`。
- 商业使用 Qwen 底座或其衍生权重，需要向 Alibaba Cloud 单独申请授权。
- 必须保留：*Qwen is licensed under the Qwen RESEARCH LICENSE AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved.*
- **Improved using Qwen.**

## 项目介绍

- [项目介绍](docs/Luna-Ultra-1214-intro.md)
- [English introduction](docs/Luna-Ultra-1214-intro-en.md)
- [对比测评](docs/Luna-Ultra-1214-comparison-report.md)
- [隐藏搜索测试](docs/memory-search-test.md)

## 下载

模型、Mac App 和最终打包见 [Releases](https://github.com/HuaCLuoX/Luna-Ultra-1214/releases)。
