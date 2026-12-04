# RustPS2 Android shell

This is an early Android UI prototype built with Kotlin and Jetpack Compose. It currently implements:

1. Welcome screen with BIOS/game ownership notes.
2. Android system folder picker for a user-supplied BIOS folder.
3. A basic extension-based scan for possible BIOS files (`.bin`, `.rom`, `.img`).
4. Android system folder picker and a local list of game images (`.iso`, `.chd`, `.cso`, `.zso`).
5. A minimal dark navy / neon cyan UI.
6. A small JNI bridge that returns a truthful Rust-core capability summary; the UI remains usable if the native library is missing.

## Open and build in Android Studio

Open `apps/android` as an Android Studio project. Use JDK 17, Android SDK Platform 35, and Build Tools 35.0.0. The project uses Android Gradle Plugin 8.7.3, compatible with Gradle 8.9.

The app can be built without the native library for UI development; the status line will say that the native bridge is not packaged. To include the Rust bridge locally, install Rust stable, the `aarch64-linux-android` target, Android NDK, and `cargo-ndk`, then from the repository root run:

```sh
cargo ndk -t arm64-v8a -o apps/android/app/src/main/jniLibs build --release -p ps2-android
cd apps/android
gradle --no-daemon assembleDebug
```

The expected APK path is `apps/android/app/build/outputs/apk/debug/app-debug.apk`.

GitHub Actions is configured in `.github/workflows/android-build.yml`. It builds the Rust JNI library for ARM64, runs workspace tests, assembles the debug APK, and uploads it as an artifact. Check the actual run result before treating the APK as verified.

## Current limitations

- This is UI, file-selection plumbing, and a diagnostic JNI bridge—not a playable emulator.
- BIOS scanning checks file extensions only; it does not validate BIOS contents or compatibility.
- Folder scanning currently checks the selected folder's immediate children only.
- Selected folders and game selection are held in UI state; full persistent setup/library management is not yet implemented.
- No BIOS or game files are bundled or downloaded.
- JNI only reports the prototype's capability status; no game execution, graphics renderer, audio engine, or controller input is wired up.
- The Android build has not been verified by a completed CI run yet.

## Next milestones

- Confirm the Android CI build succeeds and fix any compiler errors it reports.
- Persist setup/library state and improve folder scanning/error handling.
- Add CPU instruction tests and a deliberate, testable native API.
- Add real BIOS format validation and error reporting.
- Implement actual PS2 subsystems before advertising game compatibility.
