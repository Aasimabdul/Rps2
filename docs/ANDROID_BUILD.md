# Android build notes

The Android app shell lives in `apps/android` and uses Kotlin, Jetpack Compose, and the Android Storage Access Framework for user-selected folders. A minimal JNI crate, `crates/ps2-android`, now exposes a capability-status string from `ps2-core`; it is diagnostic only and cannot execute games.

## Local UI-only build

Requirements:

- JDK 17
- Android SDK Platform 35 and Build Tools 35.0.0
- Gradle 8.9 (compatible with Android Gradle Plugin 8.7.3)

From the repository root:

```sh
cd apps/android
gradle --no-daemon assembleDebug
```

Without a packaged native library, the UI remains usable and displays that the native bridge is not packaged.

## Build with Rust JNI bridge

Requirements: Rust stable, Android NDK, `aarch64-linux-android` Rust target, and `cargo-ndk`.

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk --locked
cargo test --workspace
cargo ndk -t arm64-v8a -o apps/android/app/src/main/jniLibs build --release -p ps2-android
cd apps/android
gradle --no-daemon assembleDebug
```

The Android CI workflow at `.github/workflows/android-build.yml` performs the native ARM64 build, Rust workspace tests, APK assembly, and artifact upload. A workflow definition being committed does not mean it has passed; inspect the actual run before treating an APK as verified.

## Scope and limitations

The JNI boundary currently exports only a capability summary. It does not expose CPU stepping, load BIOS images, boot games, or implement PS2 hardware. Further native APIs should be small, deterministic, tested, and explicit about unsupported behavior. Never claim game compatibility until the required hardware subsystems and real-game tests exist.
