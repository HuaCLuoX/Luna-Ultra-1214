# Luna-Ultra-1214 本地对比测试

测试机：Apple M5 Pro，64GB，MLX
测试日期：2026-12-15

记录条数说明：表中的 100,000 是合成记忆记录条数，不是 token 数。此前 10,000 条记录约为 1M token 量级；没有测试 1,000,000 条记录。

> 测试范围说明：以上结果仅来自同一台 Apple M5 Pro 64GB、MLX、特定模型版本和特定运行配置。不同设备、不同内存/芯片、不同量化方式、不同推理后端或不同模型批次都可能产生不同结果；不能把这份数据当作所有设备或所有配置下的通用结论。

## 一、记忆问答对比

对照行使用各模型**原始底座权重**，不使用本地微调版本。

同一组测试：

```text
TimlMemBench 中文前 40 个可回答问题
每题把 question-local memory_items 全部放进 prompt
不经过外部检索，纯看模型读记忆后的回答
用字符 bigram F1，F1≥0.5 记为达标
```

| 模型 | 参数 | 权重 | 原生上下文（配置） | 记忆问答平均 F1 | F1≥0.5 | 输出速度 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Qwen2.5-1.5B-Instruct | 1.5B | 0.84GB | 32,768 | 0.387 | 15/40 | 225.8 tok/s |
| Qwen2.5-3B-Instruct | 3B | 1.63GB | 32,768 | 0.343 | 4/40 | 122.9 tok/s |
| Luna-Ultra-1214 | 3B | 1.74GB | 32,768 | **0.523** | **22/40** | **121.5 tok/s** |
| Qwen2.5-7B-Instruct | 7B | 4.02GB | 32,768 | 0.400 | 10/40 | 63.6 tok/s |
| Hermes-4-14B-abliterated | 14B | 7.72GB | 40,960 | 0.277 | 3/40 | 32.1 tok/s |

> Luna-Ultra-1214 是本项目模型；其余四行是原始底座模型，不是本地微调版本。



原始结果：

- `docs/compare_memory_base_results.json`
- `docs/compare_speed_base_results.json`

## 二、输出速度

同一 M5 Pro，MLX，同一提示词：

```text
请从 1 数到 300，每个数字之间用空格分隔，不要省略。
max_tokens=256，预热一次，跑 3 次取最快
```

| 模型 | 输出 token | 秒 | tok/s |
| --- | ---: | ---: | ---: |
| Qwen2.5-1.5B-Instruct | 256 | 1.13 | 225.8 |
| Qwen2.5-3B-Instruct | 256 | 2.08 | 122.9 |
| Luna-Ultra-1214 | 256 | 2.11 | 121.5 |
| Qwen2.5-7B-Instruct | 256 | 4.03 | 63.6 |
| Hermes-4-14B-abliterated | 256 | 7.96 | 32.1 |

## 三、上下文和记忆长度

| 模型 | 原生上下文 | 已验证外部记忆 |
| --- | ---: | ---: |
| Luna-Ultra-1214 | 32,768（配置） | 10,000 / 100,000 条合成记忆 top-1 20/20；重启后 20/20 |
| Qwen2.5-7B-Instruct | 32,768（配置） | 非本项目，未接外部记忆 |
| Hermes-4-14B-abliterated | 40,960（配置） | 非本项目，未接外部记忆 |

Luna-Ultra-1214 不是原生 1M 注意力模型。它的外部记忆有持久化 SQLite、分层摘要和隐藏搜索。

## 四、怎么读这张表

```text
1. 同一个 40 题记忆测试：
   Luna-Ultra-1214 的 F1 0.523，高于 Qwen2.5-7B-Instruct 的 0.400、
   Hermes-4-14B-abliterated 的 0.277、Qwen2.5-3B-Instruct 的 0.343、
   Qwen2.5-1.5B-Instruct 的 0.387

2. 输出速度：
   Luna-Ultra-1214 约 121.5 tok/s
   Qwen2.5-7B-Instruct 约 63.6 tok/s
   Hermes-4-14B-abliterated 约 32.1 tok/s
   约比 7B 快 1.9 倍，比 14B 快 3.8 倍

3. 但不能因此说 Luna-Ultra-1214 全面超过 7B/14B：
   这是单一记忆 QA 子集；对照模型没有做过本项目的记忆训练
```

## 五、结论

```text
在“本地记忆问答”这个任务上，3B Luna-Ultra-1214 有竞争力：
- 记忆题 F1 0.523
- 输出约 121.5 tok/s
- 外部记忆可扩到 100k 条记录
- 仍然可以正常聊天

在通用知识和复杂推理上，不能拿这个 40 题结果给 3B 背书。
```

## 六、重要限制

```text
40 题子集，样本偏小
F1 是代理指标，官方用离线 heuristic judge
Luna-Ultra-1214 是当前正式版本（v14）
3B 的时间状态、Revoke、Supersede 仍未解决
100k 查询延迟会增长，不是常量时间
```
