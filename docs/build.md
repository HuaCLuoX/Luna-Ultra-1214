# Build roadmap

## Current verified artifacts

- v14 converted to Q4_K_M GGUF.
- llama.cpp CLI loads the GGUF.
- Web UI prototype exists at `web/index.html`.
- Repo committed locally.

## Next phases

1. Rust memory core: SQLite + BM25 + hidden search protocol.
2. Tauri 2 shell + Rust inference bridge (llama.cpp).
3. macOS build and smoke test.
4. Android debug APK.
5. iOS/iPad Xcode project and CI build.
6. GitHub Actions release workflow.

## Toolchain

```text
Node 26.15
pnpm 11.28
Rust 1.100 / Cargo
llama.cpp (Homebrew)
JDK 27
Android SDK + NDK
Xcode: not installed on this machine
```
