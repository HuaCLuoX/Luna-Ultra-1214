# Release assets

GitHub Release assets are not stored in Git. The current release targets
`Luna-1215` (v0.2.0). The previous `v0.1.0` release contains historical v14
assets.

## Luna-1215 assets

| Asset | Size | Notes |
| --- | ---: | --- |
| `Luna-1215-Q4_K_M.gguf.partNN` | ~100MB each | standalone model, split for upload |
| `Luna-1215.zip.partNN` | ~100MB each | final package, split for upload |
| `SHA256SUMS` | small | checksums and license notes |

Final package contents:

```text
Luna-1215.app
Luna-1215-Q4_K_M.gguf
adapter/
README.md
LICENSE / LICENSE-QWEN-RESEARCH.txt / NOTICE / MODEL_LICENSE.md
```

The old v0.1.0 release was removed. The Android APK and iOS Xcode project
were built against v14 and were not rebuilt for Luna-1215.

## Reconstruct the final zip

```bash
cat Luna-1215-Q4_K_M.gguf.part* > Luna-1215-Q4_K_M.gguf
cat Luna-1215.zip.part* > Luna-1215.zip
```

## Checksums

See `SHA256SUMS` in the release.

## Model license

- New project code and training code: Apache-2.0 (`LICENSE`).
- Qwen/Qwen2.5-3B-Instruct base weights: Qwen Research License, non-commercial.
- Luna-L1-Ultra-3B, Luna-Ultra-1214 (v14) and Luna-1215 weights, and builds
  containing them: Qwen Research License, non-commercial.
- Commercial use of the Qwen base or derivative weights requires a separate
  license from Alibaba Cloud.
- Include `LICENSE-QWEN-RESEARCH.txt` and `NOTICE` with every model/build
  distribution.
- Required attribution: "Qwen is licensed under the Qwen RESEARCH LICENSE
  AGREEMENT, Copyright (c) Alibaba Cloud. All Rights Reserved."
- Improved using Qwen.

## GitHub upload limits

GitHub Release assets have a per-file size limit below 2GB. The final package
is split into `partNN` files. Upload each part separately and keep the
reconstruction command above in the release description.

The repository's `v0.1.0` assets are historical. Do not describe them as the
current Luna-1215 build.
