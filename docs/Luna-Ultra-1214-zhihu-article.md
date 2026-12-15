# 把 1M 上下文拿掉之后：Luna-Ultra-1214 的 3B 本地长期记忆实验

> Historical v14 draft. The current model is Luna-1215; see [`README.md`](../README.md) and [`Luna-Ultra-1214-comparison-report.md`](Luna-Ultra-1214-comparison-report.md) for current numbers. The "1M not tested" note in this draft is superseded by the 1M-record retrieval tests.

仓库：https://github.com/HuaCLuoX/Luna-Ultra-1214

> 一个 3B 聊天模型，不靠原生 1M 注意力，而是让模型自己决定什么时候去检索旧记忆。

## 先说结论

Luna-Ultra-1214 是一个本地 3B 聊天模型 + SQLite 外部记忆。它的思路不是把模型的注意力窗口硬拉到 1M，而是：

- 模型原生上下文保留有限工作窗口（位置上限 32K，当前训练窗口 2K）
- 超出窗口的历史写入 SQLite
- 模型在需要时输出隐藏的搜索动作
- 系统检索旧记忆，再把片段交回模型回答
- 用户只看到正常聊天，看不到 `<search>` 标签

一句话：**这是一个会自己去找旧记忆的 3B 聊天模型，不是一个原生 1M 上下文模型。**

## 我的理论：长期记忆不必全部放进注意力

小模型直接吃几十万 token 不现实：内存不够、训练长度不够，小模型在超长上下文里也容易丢信息。

所以我把记忆拆成两层：

```text
原生上下文：32K（模型配置上限；当前训练长度 2K）
超出原生窗口的记忆：本地 SQLite，需要时内部检索
```

关键点不是外挂一个搜索工具，而是让模型自己拥有四步行为：

```text
判断是否需要搜索
生成搜索词
阅读检索片段
决定如何回答
```

如果这条路成立，同一个 3B 模型就可以随着外部记忆增长处理更长的历史，而不需要把全部记忆烤进权重。

## 同机实测

测试条件：Apple M5 Pro 64GB，MLX；40 题 TimlMemBench 中文记忆题；同样的 memory items 直接放进 prompt，不经过外部检索，纯看模型读记忆后的回答。

对照行使用原始底座权重，不使用本地微调版本。

| 模型 | 参数 | 记忆 F1 | F1≥0.5 | 输出速度 |
| --- | ---: | ---: | ---: | ---: |
| Qwen2.5-1.5B-Instruct | 1.5B | 0.387 | 15/40 | 225.8 tok/s |
| Qwen2.5-3B-Instruct | 3B | 0.343 | 4/40 | 122.9 tok/s |
| **Luna-Ultra-1214** | **3B** | **0.523** | **22/40** | **121.5 tok/s** |
| Qwen2.5-7B-Instruct | 7B | 0.400 | 10/40 | 63.6 tok/s |
| Hermes-4-14B-abliterated | 14B | 0.277 | 3/40 | 32.1 tok/s |

在记忆问答这个任务上，Luna-Ultra-1214 的 F1 是 0.523，高于 Qwen2.5-7B 的 0.400 和 Hermes-4-14B 的 0.277。输出速度约 121.5 tok/s，约为 Qwen2.5-7B 的 1.9 倍、Hermes-4-14B 的 3.8 倍。

但这不代表它全面超过 7B/14B：

```text
只有 40 题
单一记忆 QA 子集
对照模型没有做过本项目的记忆训练
F1 是代理指标，不是官方完整评测
```

测试范围说明：以上数据来自同一台 Apple M5 Pro 64GB、MLX、特定模型版本和运行配置；不同设备、内存、量化方式、推理后端或模型批次都可能产生不同结果，不能代表所有设备。

## 已经验证的成果

- Mac app 里实际验证了隐藏搜索：旧事实放在最近 10 条之外，中间插入 12 条新对话，app 仍通过 SQLite/BM25 回答正确。
- 普通聊天、模型身份、SQLite 对话记录已经在 Mac app 验证。
- Android aarch64 debug APK 已经在 Android 14 arm64 模拟器启动并完成身份回答。
- 100,000 条合成记忆：top-1 检索 20/20，重启后仍是 20/20；查询 p50 约 459ms。
- 10,000 条合成记忆：top-1 20/20。
- v14 测试集 65 个通过；官方测试集 16 个通过。
- TimlMemBench dev 64.7%（133 题），holdout 可答题 58.1%（117 题）；当前评分使用离线 heuristic。

注意：100,000 是记忆记录条数，不是 token 数。没有测试过 1,000,000 条记录；模型原生窗口仍是 32K 配置 / 2K 训练。

## 工程状态

```text
macOS：Tauri 2 + Rust + llama.cpp + SQLite，已构建并验证
Android：aarch64 debug APK，已在 Android 14 arm64 模拟器验证
iPhone / iPad：Xcode 工程已生成，本机因缺完整 Xcode 未编译
GitHub Actions：已配置 macOS / Android / iOS Simulator workflow
```

模型和应用包通过 GGUF + llama.cpp 本地加载，不是从 LM Studio 加载外部模型；Android 端会把模型从 APK 资源复制到应用数据目录。

建议最低配置：

```text
macOS：Apple Silicon，16GB 内存
iPhone / iPad：8GB 内存，iOS 17+
Android：arm64，8GB 内存，Android 11+
```

低内存设备还需要真机测试。

## 还没验证的部分

```text
没有测试 1,000,000 条记忆记录
没有跑完整 979 题 TimlMemBench 官方指标
原生 32K 窗口的端到端质量还没有单独基准
iOS/iPad 还没有完成本地真机编译
raw-native Supersede / 多证据 / 时间状态仍未完全解决
```

它是可运行、可测试的工程版本，不是“长期记忆已经全部解决”的完成品。

## 开源

源码：https://github.com/HuaCLuoX/Luna-Ultra-1214

许可证：本项目新增代码和训练代码为 Apache-2.0；Qwen2.5-3B-Instruct 底座、Luna-Ultra-1214 权重及包含权重的安装包为 Qwen Research License，仅非商业用途。Improved using Qwen。

Release 里包含 macOS app、Android debug APK、GGUF Q4_K_M、iOS Xcode 工程和 SHA256SUMS。
