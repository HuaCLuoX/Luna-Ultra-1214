# Release assets

This directory is generated locally and is not committed to Git.

Planned GitHub Release assets:

| Asset | Size | Notes |
| --- | ---: | --- |
| `Luna-Ultra-1214-macOS.zip` | ~1.7GB | macOS Apple Silicon Tauri app, model included |
| `Luna-Ultra-1214-Android-debug.apk.part00` | ~1.9GB | Android aarch64 debug APK split part 1 |
| `Luna-Ultra-1214-Android-debug.apk.part01` | ~258MB | split part 2 |
| `Luna-Ultra-1214-Q4_K_M.gguf` | ~1.8GB | standalone model |
| `Luna-Ultra-1214-iOS-Xcode-project.zip` | ~216KB | Xcode project, no model inside |
| `SHA256SUMS` | small | checksums |

To reconstruct the Android APK:

```bash
cat Luna-Ultra-1214-Android-debug.apk.part00 \
    Luna-Ultra-1214-Android-debug.apk.part01 \
    > Luna-Ultra-1214-Android-debug.apk
```

## Checksums

See `SHA256SUMS`.

## Model license

- New project code and training code in this repository: Apache-2.0 (`LICENSE`).
- Qwen/Qwen2.5-3B-Instruct base weights: Qwen Research License Agreement, non-commercial.
- Luna-L1-Ultra-3B and Luna-Ultra-1214 v14 weights, and builds containing them: Qwen Research License Agreement, non-commercial.
- Commercial use of the Qwen base or derivative weights requires a separate license from Alibaba Cloud.
- Include `LICENSE-QWEN-RESEARCH.txt` and `NOTICE` with every model/build distribution.
- Required attribution: "Qwen is licensed under the Qwen RESEARCH LICENSE AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved."
- Improved using Qwen.
- Base model source: Qwen/Qwen2.5-3B-Instruct.
- Qwen Research License is non-commercial only (research/evaluation). Commercial use requires a separate license from Alibaba Cloud. Comply with applicable export controls and the Rules of Use.

## GitHub upload limits

GitHub Release assets have a per-file size limit. The Android APK is split for
that reason. Upload each `partNN` file separately and keep this note in the
release description.
