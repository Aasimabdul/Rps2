# Android build notes

The Android app shell is not implemented in this starter.

## Prerequisites

- Android Studio
- Android SDK and Android NDK
- Rust stable
- `aarch64-linux-android` target
- `cargo-ndk`
- Gradle wrapper in the future Android app project

## Rust target setup

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo test --workspace
cargo ndk -t arm64-v8a build --release
```

Before native packaging can work, add a `cdylib` crate, JNI/FFI entry points, Android Gradle project, manifest, and appropriate `jniLibs/arm64-v8a` integration. Do not mark an Android APK as built until an actual device/emulator build succeeds.
