# Luna-Ultra-1214

> 3B 本地聊天模型 + 隐藏内部检索 + SQLite 长期记忆

## 它不是

```text
不是原生 1M 上下文模型
不是把长期记忆全部烤进权重
不是搜索工具
不是记忆管理器
```

## 它是

```text
一个仍然可以正常聊天的本地 3B 模型
一个由模型自己决定何时搜索的内部搜索层
一个持久化到 SQLite 的外部记忆
一个不把 <search> 标签暴露给用户的聊天界面
```

用户像平常一样说话。

```text
用户：林舟的旧怀表放在哪？
Luna：放在临川的书房。
```

中间发生过什么，用户看不到：

```text
模型判断要搜索
→ 生成搜索词
→ 查 SQLite / BM25
→ 读取旧片段
→ 再用 3B Reader 回答
```

上下文不是靠把窗口拉到 1M 得到的。  
模型窗口仍是有限的，外部记忆可以继续增长。

## 理论假设

这个项目要验证的不是“把 3B 的注意力硬拉到 1M”，而是另一条路线：

> 小模型的长期记忆不必全部放进注意力窗口。可以把记忆放到外部数据库，让模型自己学习什么时候搜索、搜什么、读到片段后怎么回答；模型仍然是一个聊天模型。

具体假设：

1. 模型原生上下文保留有限的工作窗口（位置上限 32K，当前训练窗口 2K）。
2. 超出原生窗口的历史对话不再硬塞进上下文，而是写入 SQLite 外部记忆。
3. 模型在需要时输出隐藏的搜索动作，系统检索旧记忆后再交回模型阅读。
4. 用户只看到正常聊天，不看到搜索标签和数据库操作。
5. 如果假设成立，同一个 3B 模型可以随着外部记忆增长而处理更长的历史，而不需要把全部记忆烤进权重。

关键不是“外挂一个搜索工具”，而是让模型自己拥有：

```text
判断是否需要搜索
生成搜索词
阅读检索片段
决定如何回答
```

## 为什么这样做

3B 模型直接吃几十万 token 不现实：

```text
显存/内存不够
训练长度不够
小模型在超长上下文里很容易丢信息
```

所以 Luna-Ultra-1214 把记忆拆成两层：

```text
原生上下文：32K（模型配置上限；当前训练窗口 2K）
超出原生窗口的记忆：本地 SQLite 数据库，需要时由模型内部检索
```

搜索动作是模型自己的行为，不是把模型包装成通用搜索 API。

## 同机实测

同一台 M5 Pro 64GB，同样的 40 题 TimlMemBench 中文记忆题。  
每题把同样的 memory items 直接放进 prompt，不经过外部检索，先只比较“读记忆和回答”。

对照行使用原始底座权重，不使用本地微调版本；Luna-Ultra-1214 是本项目模型。

| 模型 | 参数 | 记忆 F1 | F1≥0.5 | 输出速度 |
| --- | ---: | ---: | ---: | ---: |
| Qwen2.5-1.5B-Instruct | 1.5B | 0.387 | 15/40 | 225.8 tok/s |
| Qwen2.5-3B-Instruct | 3B | 0.343 | 4/40 | 122.9 tok/s |
| Luna-Ultra-1214 | 3B | **0.523** | **22/40** | **121.5 tok/s** |
| Qwen2.5-7B-Instruct | 7B | 0.400 | 10/40 | 63.6 tok/s |
| Hermes-4-14B-abliterated | 14B | 0.277 | 3/40 | 32.1 tok/s |

结论：

```text
Luna-Ultra-1214 的 F1 0.523，高于 Qwen2.5-1.5B/3B/7B 原始底座和 Hermes-4-14B 对照
输出约 121.5 tok/s，约为 Qwen2.5-7B 的 1.9 倍、Hermes-4-14B 的 3.8 倍
```

但这不代表“全面超过 Qwen2.5-7B / Hermes-4-14B”：

```text
只有 40 题
单一记忆 QA 子集
对照模型没有做过本项目的记忆训练
F1 是代理指标，不是官方完整评测
```



> 以上为单台 Apple M5 Pro 64GB、MLX、特定模型版本与运行配置的测试；不代表其他设备、内存、量化格式、推理后端或模型批次。不同配置下速度和记忆分数都可能变化。

完整测试过程和数据见：

- [对比测试报告](Luna-Ultra-1214-comparison-report.md)

## 上下文和记忆长度

| 项目 | Luna-Ultra-1214 |
| --- | --- |
| 架构 | Qwen2，3B，4-bit |
| 权重 | 约 1.6GB，MLX / GGUF Q4_K_M |
| 原生位置上限 | 32,768（配置值） |
| 训练长度 | 2K |
| 原生上下文 | 32K 配置上限（当前训练窗口 2K） |
| 超出窗口的记忆 | SQLite + BM25，实测到 100,000 条合成记录 |

记录条数说明：100,000 是记录条数，不是 token 数。此前 10,000 条记录约为 1M token 量级；没有测试 1,000,000 条记录。

100,000 条记录测试结果：

```text
top-1 检索：20/20
重启后：20/20
查询 p50：约 459ms
```

这不是原生注意力窗口，而是外部记忆检索。  
准确说法是：

> Luna-Ultra-1214 是一个带有可扩展外部记忆的 3B 聊天模型，不是原生 1M 上下文模型。

## 已经验证的成果

### 机制验证

- Mac app 已验证隐藏搜索：一条旧事实放在最近 10 条之外，后面插入 12 条新对话，app 仍回答“放在临川的书房”。
- 模型身份、普通聊天、SQLite 对话记录已在 Mac app 验证。
- Android aarch64 debug APK 已在 Android 14 arm64 模拟器启动并完成身份回答。
- SQLite 隐藏搜索代码路径在 Mac app 中被实际触发并返回正确旧事实。

### 本模型测试结果

| 测试 | 结果 | 口径 |
| --- | --- | --- |
| TimlMemBench dev | 64.7%（133 题） | 离线 heuristic |
| TimlMemBench holdout 可答题 | 58.1%（117 题） | 离线 heuristic |
| 严格聊天回归 | 7/7 | 功能、路由、标签隐藏 |
| v14 测试集 | 65 个通过 | 1 个因缺原底座跳过 |
| 官方测试集 | 16 个通过 | 官方 release 校验 |
| 10,000 条合成记忆检索 | top-1 20/20 | 检索测试 |
| 100,000 条合成记忆检索 | top-1 20/20；重启后 20/20 | 检索测试 |

### 同机对比测试

同一台 M5 Pro 64GB、40 题 TimlMemBench 中文记忆题、同样的 memory items、纯读记忆：

以上对照行均为原始底座权重，不使用本地微调版本。

| 模型 | 参数 | 记忆 F1 | F1≥0.5 | 输出速度 |
| --- | ---: | ---: | ---: | ---: |
| Qwen2.5-1.5B-Instruct | 1.5B | 0.387 | 15/40 | 225.8 tok/s |
| Qwen2.5-3B-Instruct | 3B | 0.343 | 4/40 | 122.9 tok/s |
| Luna-Ultra-1214 | 3B | **0.523** | **22/40** | **121.5 tok/s** |
| Qwen2.5-7B-Instruct | 7B | 0.400 | 10/40 | 63.6 tok/s |
| Hermes-4-14B-abliterated | 14B | 0.277 | 3/40 | 32.1 tok/s |

```text
在这组 40 题记忆 QA 子集上，Luna-Ultra-1214 的 F1 高于 Qwen2.5-1.5B/3B/7B 和 Hermes-4-14B 对照
输出约 121.5 tok/s，约为 Qwen2.5-7B 的 1.9 倍、Hermes-4-14B 的 3.8 倍
```

> 测试范围：以上是同一台 Apple M5 Pro 64GB、MLX、特定模型版本与运行配置的单机结果；不代表所有设备、内存、量化格式、推理后端或模型批次。

### 已经构建的工程产物

- macOS：Tauri 2 + Rust + llama.cpp + SQLite，已构建并验证。
- Android：aarch64 debug APK，已在 Android 14 arm64 模拟器验证。
- iOS / iPad：Xcode 工程已生成，本机因缺完整 Xcode 未编译。
- GitHub Actions：已配置 macOS / Android / iOS Simulator 构建 workflow。

### 尚未验证

```text
没有测试 1,000,000 条记忆记录
没有跑完整 979 题 TimlMemBench 官方指标
原生 32K 窗口的端到端质量还没有单独基准
iOS/iPad 还没有完成本地真机编译
raw-native Supersede / 多证据 / 时间状态仍未完全解决
```

## 工程状态

```text
macOS：Tauri 2 + Rust + llama.cpp + SQLite，已构建并验证
Android：aarch64 debug APK，已在 Android 14 arm64 模拟器验证
iPhone / iPad：Xcode 工程已生成；需要 Xcode 或 GitHub Actions 构建
GitHub Actions：包含 macOS / Android / iOS Simulator 构建 workflow
```

应用内模型是通过 GGUF + llama.cpp 加载的，不是加载 LM Studio 外部模型。  
Android 端模型从 APK 资源复制到应用数据目录后加载。

硬件门槛建议：

```text
macOS：Apple Silicon，16GB 内存
iPhone / iPad：8GB 内存，iOS 17+
Android：arm64，8GB 内存，Android 11+
```

3B Q4 模型约 1.8GB，应用安装包约 2.5GB 级；低内存设备仍需真机验证。

## 开源

- 源码：[HuaCLuoX/Luna-Ultra-1214](https://github.com/HuaCLuoX/Luna-Ultra-1214)
- 本项目新增代码与训练代码：Apache-2.0
- Qwen2.5-3B-Instruct 底座、Luna-L1-Ultra-3B 与 Luna-Ultra-1214 v14 权重，以及包含权重的安装包：Qwen Research License，非商业用途
- 底模来源：https://huggingface.co/Qwen/Qwen2.5-3B-Instruct
- 商业使用 Qwen 底座或其衍生权重，需要向 Alibaba Cloud 单独申请授权
- 随模型/构建分发时必须附带 `LICENSE-QWEN-RESEARCH.txt` 和 `NOTICE`，并在相关文档中保留 “Improved using Qwen”
- 遵守适用的出口管制与 Rules of Use；许可证不允许商业使用
- 必保留署名：*Qwen is licensed under the Qwen RESEARCH LICENSE AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved.*
- 第三方组件保留各自许可证：llama.cpp、Tauri、TimlMemBench

**Improved using Qwen.**

模型权重不进 Git 仓库本体，放在 GitHub Releases。  
Release 资产包含：

```text
macOS app zip
Android APK（分卷）
GGUF Q4_K_M
iOS Xcode 工程
SHA256SUMS
```

## 目前的限制

```text
raw-native Supersede 仍是 0
部分长期记忆治理轴仍然薄弱
多证据任务基础版仍会失败
当前评分使用离线 heuristic
100k 记忆后会增长查询延迟
iOS/iPad 还没有在本机完成编译
```

所以它是可运行、可测试的工程版本，不是“长期记忆已经全部解决”的完成品。

## 一句话

**Luna-Ultra-1214 不是把上下文拉得更长的模型，而是一个会自己去找旧记忆的 3B 聊天模型。**
