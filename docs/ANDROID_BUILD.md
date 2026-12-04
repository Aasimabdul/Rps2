# Android build notes

The Android app shell lives in `apps/android` and uses Kotlin, Jetpack Compose, and the Android Storage Access Framework for user-selected folders.

## Local build

Requirements:

- JDK 17
- Android SDK Platform 35 and Build Tools 35.0.0
- Gradle 8.9 (compatible with Android Gradle Plugin 8.7.3)

From the repository root:

```sh
cd apps/android
gradle --no-daemon assembleDebug
```

The debug APK should be created at:

```
apps/android/app/build/outputs/apk/debug/app-debug.apk
```

The repository's GitHub Actions workflow at `.github/workflows/android-build.yml` runs this build for Android-project changes and uploads the APK as a workflow artifact. A workflow definition being committed does not itself mean the build has passed; check the Actions run for the actual result.

## Rust native integration (not implemented yet)

The current Android app does not load a Rust native library. Before Rust can be called from Android, the project needs a deliberate FFI boundary, an Android-targeted Rust library, and packaging for each supported ABI.

A likely first target is `arm64-v8a`:

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo test --workspace
cargo ndk -t arm64-v8a build --release
```

Those commands are a future integration checklist, not a claim that the native Android library currently builds. Do not mark an APK or Rust integration as verified until the corresponding CI job or local/device build actually succeeds.
