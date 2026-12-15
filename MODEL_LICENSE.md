# Model license / 模型许可证

This repository separates code from model weights:

| Part | License |
| --- | --- |
| New project code and training code in this repository | Apache-2.0 (`LICENSE`) |
| Qwen base weights (`Qwen/Qwen2.5-3B-Instruct`) | Qwen Research License Agreement (`LICENSE-QWEN-RESEARCH.txt`) |
| `Luna-Ultra-1214` v14 weights and app builds containing them (historical) | Qwen Research License Agreement |
| `Luna-1215` weights and app builds containing them | Qwen Research License Agreement |
| Third-party components (llama.cpp, Tauri, TimlMemBench, etc.) | Their own licenses |

## Qwen Research License

The base model is `Qwen/Qwen2.5-3B-Instruct` (Copyright (c) Alibaba Cloud).
Its license is the Qwen Research License Agreement, not Apache-2.0.
The model is for non-commercial research/evaluation use; commercial use
requires a separate license from Alibaba Cloud.

The full license text is in `LICENSE-QWEN-RESEARCH.txt`.

Source:

```text
Base model: https://huggingface.co/Qwen/Qwen2.5-3B-Instruct
License:    https://huggingface.co/Qwen/Qwen2.5-3B-Instruct/blob/main/LICENSE
```

Redistribution conditions (Qwen Research License, sections 3 and 4):

- Give every recipient a copy of the Qwen Research License.
- Retain the required attribution notice in a `NOTICE` file.
- Cause modified files to carry prominent notices that changes were made.
- Display "Built with Qwen" or "Improved using Qwen" in related product documentation.
- The Materials are non-commercial only: "Non-Commercial" means research or evaluation purposes only. Commercial use requires a separate license from Alibaba Cloud.
- Comply with applicable export controls and the Rules of Use.
- No trademark license is granted beyond the required notices.

Required notice:

> Qwen is licensed under the Qwen RESEARCH LICENSE AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved.

This project is **Improved using Qwen**.

Model lineage:

```text
Qwen/Qwen2.5-3B-Instruct
  -> Luna-L1-Ultra-3B
  -> Luna-Ultra-1214 (v14, historical)
  -> Luna-1215
```

Project code is Apache-2.0 and may be used commercially. The model weights
and binaries that bundle those weights remain subject to the Qwen Research
License and are non-commercial unless a separate Qwen commercial license is
obtained.
