# iOS / iPad build

## Status

- Xcode project generated: `src-tauri/gen/apple/luna-app.xcodeproj`
- Not built on this machine because full Xcode is not installed.
- Rust target setup and Tauri iOS project generation are complete.

## Build (requires Xcode)

```bash
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
pnpm tauri ios init          # only needed once
pnpm tauri ios build
```

Open the generated project in Xcode to choose a simulator, a personal Apple ID
team, or a paid developer team.

## Signing

- No paid account: use Xcode's free personal team for a connected iPhone/iPad.
- Free personal provisioning expires and must be renewed.
- Public App Store distribution needs an Apple Developer account.
- A Mac with Xcode is required for local device builds.

## CI

The open-source repository can build the iOS simulator target on a macOS GitHub
Actions runner. Device signing should stay local because it requires a private
Apple identity.
