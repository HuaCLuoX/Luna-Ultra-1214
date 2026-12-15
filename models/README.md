# Models

模型权重不放进 Git 仓库；放在 GitHub Releases。

当前模型：

```text
Luna-1215-Q4_K_M.gguf
size: ~1.8GB
SHA-256: 466f20b5e2e680696e588350d25daba22d26c83c1e7a0908dd275588952cece2
```

内部实验：v19/v21 50/50 adapter 合并。
模型原生上下文配置：32,768；不是原生 1M token 上下文。

## 格式说明

- `Q4_K_M`：移动端 / 桌面端统一推理目标。
- 源模型是 4-bit MLX；转换前需要先在副本中反量化为 F16 HF safetensors。
- 原 v14 源码和原始模型目录不会在转换时被修改。
- 转换脚本会创建 `gguf-work/`、`dq/`、`fused/` 等临时目录。

## 发布前检查

1. Qwen2.5-3B-Instruct 底座、Luna-L1-Ultra-3B、Luna-Ultra-1214 (v14) 与 Luna-1215 权重使用 Qwen Research License（非商业）；随发布附带 `LICENSE-QWEN-RESEARCH.txt` 与 `NOTICE`。
2. 商业使用需向 Alibaba Cloud 单独申请授权；代码 Apache-2.0 不覆盖模型权重。
3. 确认 TimlMemBench 衍生数据的 CC BY 4.0 归属。
4. 不要把用户 SQLite 数据库或真实对话放进 Release。
5. `1M` 指外部记忆记录，不是 token；不要写成原生 1M 上下文。
