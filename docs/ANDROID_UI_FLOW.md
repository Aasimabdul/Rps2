# Android setup flow

The Android app starts with a short welcome and ownership notes. The user continues to the BIOS folder step, selects a folder through Android's Storage Access Framework, and can proceed only when a likely BIOS file extension is found. The game library step uses the same system folder picker and lists immediate children ending in ISO, CHD, CSO, or ZSO.

This is intentionally a minimal three-step flow for low-end Android devices: no heavy blur, no large image assets, and no broad storage permission. File extension checks are only a first-pass discovery mechanism and must not be presented as BIOS authenticity or compatibility verification.

The current UI is not connected to an emulator execution engine. Selecting a game only marks it selected and displays that the engine is not yet available.
