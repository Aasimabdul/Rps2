# RustPS2 Android shell

This is an early Android UI prototype built with Kotlin and Jetpack Compose. It currently implements:

1. Welcome screen with BIOS/game ownership notes.
2. Android system folder picker for a user-supplied BIOS folder.
3. A basic extension-based scan for possible BIOS files (`.bin`, `.rom`, `.img`).
4. Android system folder picker and a local list of game images (`.iso`, `.chd`, `.cso`, `.zso`).
5. A minimal dark navy / neon cyan UI.

## Open and build in Android Studio

Open the `apps/android` directory as an Android Studio project. Use JDK 17 and Android SDK Platform 35. The project uses Android Gradle Plugin 8.7.3, which is compatible with Gradle 8.9.

For a command-line debug build from the repository root:

```sh
cd apps/android
gradle --no-daemon assembleDebug
```

The expected output is `app/build/outputs/apk/debug/app-debug.apk` relative to `apps/android`.

GitHub Actions is configured in `.github/workflows/android-build.yml`. It builds the debug APK and uploads it as an artifact when the workflow completes successfully. Check the actual Actions run before treating the APK as verified.

## Current limitations

- This is UI and file-selection plumbing, not a playable emulator.
- BIOS scanning checks file extensions only; it does not validate BIOS contents or compatibility.
- Folder scanning currently checks the selected folder's immediate children only.
- Selected folders and game selection are held in UI state; full persistent setup/library management is not yet implemented.
- No BIOS or game files are bundled or downloaded.
- The Rust core is not yet connected through JNI/UniFFI, and no game execution, graphics renderer, audio engine, or controller input is wired up.
- The Android build has not been verified by a completed CI run yet.

## Next milestones

- Confirm the Android CI build succeeds and fix any compiler errors it reports.
- Persist setup/library state and improve folder scanning/error handling.
- Connect a small, testable Rust API through JNI.
- Add real BIOS format validation and error reporting.
- Implement actual PS2 subsystems before advertising game compatibility.
