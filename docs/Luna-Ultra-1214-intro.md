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

| 模型 | 参数 | 记忆 F1 | F1≥0.5 | 输出速度 |
| --- | ---: | ---: | ---: | ---: |
| Luna-L1-Pro-1.5B | 1.5B | 0.422 | 15/40 | 167.0 tok/s |
| Luna-L1-Ultra-3B base | 3B | 0.460 | 18/40 | 96.8 tok/s |
| Luna-Ultra-1214 v11 | 3B | 0.339 | 9/40 | 105.6 tok/s |
| **Luna v14 candidate** | **3B** | **0.523** | **22/40** | **109.0 tok/s** |
| Astra-2026-7B-4bit | 7B | 0.438 | 14/40 | 42.2 tok/s |
| Astra-2026V1pro-14B-4bit | 14B | 0.434 | 16/40 | 18.1 tok/s |

结论：

```text
在这组记忆 QA 子集上，3B v14 的记忆 F1 高于 7B / 14B 对照模型
v14 输出约 109 tok/s，约为 7B 的 2.6 倍、14B 的 6 倍
```

但这不是“3B 全面超过 7B/14B”：

```text
只有 40 题
单一记忆 QA 子集
7B/14B 没有做过本项目的记忆训练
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
- 许可证：Apache-2.0
- 模型权重和发布构建：随项目按 Apache-2.0 提供
- 第三方组件保留各自许可证：llama.cpp、Tauri、TimlMemBench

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
