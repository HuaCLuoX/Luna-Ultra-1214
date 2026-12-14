# Luna-Ultra-1214 v0.1.0 — draft

Local long-memory 3B chat app for macOS, Android and iPhone/iPad.
Model/runtime: llama.cpp + GGUF Q4_K_M + SQLite + BM25.

## Assets

- `Luna-Ultra-1214-macOS.zip` — Apple Silicon macOS app, model inside.
- `Luna-Ultra-1214-Android-debug.apk.part00` + `.part01` — split Android aarch64 debug APK.
- `Luna-Ultra-1214-Q4_K_M.gguf` — standalone GGUF.
- `Luna-Ultra-1214-iOS-Xcode-project.zip` — Xcode project; model not bundled in this archive.
- `SHA256SUMS`.

Reassemble Android APK:

```bash
cat Luna-Ultra-1214-Android-debug.apk.part00 Luna-Ultra-1214-Android-debug.apk.part01 > Luna-Ultra-1214-Android-debug.apk
```

## Signing

- Mac app: unsigned local app.
- Android: debug signed, side-load only.
- iOS/iPad: build with Xcode or CI; free personal signing for own devices.

## License

Repository code is Apache-2.0. Model weights are derived from Luna-L1-Ultra-3B; confirm
the base model's redistribution terms before publishing this release. This
release is kept as a draft until that is confirmed.
