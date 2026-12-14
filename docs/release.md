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

## Before publishing the model

Confirm that the Luna-L1-Ultra-3B base model license permits redistribution.
If not, publish source code and conversion scripts only. `Luna-Ultra-1214`
weights are derived from the base model and are not automatically covered by
this repository's Apache-2.0 code license.

## GitHub upload limits

GitHub Release assets have a per-file size limit. The Android APK is split for
that reason. Upload each `partNN` file separately and keep this note in the
release description.
