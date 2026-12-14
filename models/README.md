# Models

模型权重不放进 Git 仓库；放在 GitHub Releases。

当前本地产物（未发布）：

```text
Luna-Ultra-1214-v14-Q4_K_M.gguf
size: ~1.8GB
SHA-256: b5cc1ffccdcec415fd35b35f493c913cdf49d3f1a65d7e0399b0f8bec83c3d2d
```

转换流程见 `scripts/convert_v14_to_gguf.sh`。

## 格式说明

- `Q4_K_M`：移动端 / 桌面端统一推理目标。
- 源模型是 4-bit MLX；转换前需要先在副本中反量化为 F16 HF safetensors。
- 原 v14 源码和原始模型目录不会在转换时被修改。
- 转换脚本会创建 `gguf-work/`、`dq/`、`fused/` 等临时目录。

## 发布前检查

1. 确认 Luna-L1-Ultra-3B 底座许可证允许再分发。
2. 确认 TimlMemBench 衍生数据的 CC BY 4.0 归属。
3. 不要把用户 SQLite 数据库或真实对话放进 Release。
