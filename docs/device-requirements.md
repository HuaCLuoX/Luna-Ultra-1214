# Device requirements

## Target devices

| Platform | Architecture | RAM | OS | Free storage | Notes |
| --- | --- | ---: | --- | ---: | --- |
| macOS | Apple Silicon | 16GB recommended | macOS 13+ | 5GB | Intel Macs not a release target |
| iPhone / iPad | Apple Silicon GPU | 8GB | iOS 17+ | 4GB | iPhone 15 Pro / M-series iPad or better |
| Android | arm64 | 8GB | Android 11+ | 4GB | 6GB devices untested; 3B Q4 may be killed |

## App footprint

```text
GGUF Q4_K_M: about 1.8GB
Runtime + Qt/webview: roughly 500MB–1GB
SQLite memory DB: grows with history; seed DB is small
```

## Why 8GB

- Q4_K_M is ~1.8GB.
- llama.cpp needs KV cache and inference working memory.
- Mobile OS reclaims background memory aggressively.
- Devices under 8GB must be tested before being listed as supported.

## Signing without a paid developer account

- macOS: local unsigned `.app` for personal use.
- Android: debug APK side-loaded; no Play Store listing.
- iPhone/iPad: Xcode + free Apple ID personal team; expires periodically and must be re-signed.
- Public App Store / Play distribution requires the corresponding developer accounts.
