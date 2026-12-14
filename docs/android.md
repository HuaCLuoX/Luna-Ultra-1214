# Android build

## Status

- aarch64 debug APK built.
- Tested on Android 14 arm64 emulator (8GB).
- Model is bundled inside the APK and copied to app data on first launch.

## Build

```bash
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
export JAVA_HOME=/opt/homebrew/opt/openjdk/libexec/openjdk.jdk/Contents/Home
export ANDROID_HOME="$HOME/Library/Android/sdk"
export NDK_HOME="$ANDROID_HOME/ndk/23.2.8568313"
pnpm tauri android build --debug --apk --target aarch64
```

APK output:

```text
src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

Install:

```bash
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

## Model asset

APK assets contain:

```text
assets/resources/model.gguf
```

`MainActivity.ensureBundledModel()` copies it to:

```text
/data/user/0/com.stellaevanae.luna.debug/model.gguf
```

on first launch. The Rust setup loads that file. Later Rust code can skip the copy
when the file already exists.
