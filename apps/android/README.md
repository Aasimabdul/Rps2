# RustPS2 Android shell

This is an early Android UI prototype built with Kotlin and Jetpack Compose. It currently implements:

1. Welcome screen with BIOS/game ownership notes.
2. Android system folder picker for a user-supplied BIOS folder.
3. A basic extension-based scan for possible BIOS files (`.bin`, `.rom`, `.img`).
4. Android system folder picker and a local list of game images (`.iso`, `.chd`, `.cso`, `.zso`).
5. A minimal dark navy / neon cyan UI.

## Open in Android Studio

Open the `apps/android` directory as an Android Studio project. Use JDK 17 and a compatible Android Gradle Plugin 8.7.x installation, with Android SDK platform 35 installed. Sync Gradle, then run the `app` configuration on a device or emulator.

## Current limitations

- This is UI and file-selection plumbing, not a playable emulator.
- BIOS scanning checks file extensions only; it does not validate BIOS contents or compatibility.
- Folder scanning currently checks the selected folder's immediate children only.
- Selected folders and game selection are held in UI state; full persistent setup/library management is not yet implemented.
- No BIOS or game files are bundled or downloaded.
- The Rust core is not yet connected through JNI/UniFFI, and no game execution, graphics renderer, audio engine, or controller input is wired up.
- This environment has not run an Android Gradle build, so compilation and device behavior still need verification.

## Next milestones

- Add Android Gradle wrapper and CI build.
- Persist validated setup state and handle nested folders safely.
- Connect the Rust core through a narrow JNI interface.
- Add real BIOS format validation and error reporting.
- Implement actual PS2 subsystems before advertising game compatibility.
