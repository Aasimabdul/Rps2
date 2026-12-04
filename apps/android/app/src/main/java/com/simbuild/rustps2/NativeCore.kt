package com.simbuild.rustps2

/**
 * Optional diagnostics bridge to the Rust workspace.
 *
 * The UI remains usable if the native library has not been built/packaged yet.
 * This API reports prototype status only; it does not execute PS2 games.
 */
internal object NativeCore {
    private val libraryLoaded: Boolean = runCatching {
        System.loadLibrary("rustps2_android")
    }.isSuccess

    fun status(): String {
        if (!libraryLoaded) return "Native Rust bridge not packaged"
        return runCatching { nativeCoreStatus() }
            .getOrElse { "Native Rust bridge unavailable" }
    }

    @JvmStatic
    private external fun nativeCoreStatus(): String
}
