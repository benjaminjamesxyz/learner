# Android build (feat/android branch)

All features from the desktop app run 1:1 on Android — same crate, same UI, same
SQLite storage, same AI providers (Z.AI / Antigravity / OpenAI-compatible).

## Prerequisites
- Android SDK at `~/.android-sdk` (build-tools 34+, platforms; `sdkmanager "platforms;android-33"`)
- NDK 26.1+ at `~/.android-sdk/ndk/26.1.10909125`
- Rust targets: `rustup target add aarch64-linux-android`
- dioxus CLI: `cargo install dioxus-cli --version 0.7.10 --locked`
- A JDK with `javac` (system java-27 is JRE-only): `export JAVA_HOME=$HOME/.local/jdk-17`

## Build & install (device/emulator via adb)
```bash
export ANDROID_HOME=$HOME/.android-sdk
export ANDROID_NDK_ROOT=$HOME/.android-sdk/ndk/26.1.10909125
export PATH=$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH

dx build --platform android --release
# APK lands under target/dx/.../release/apk — install:
adb install -r target/dx/embedded-systems-learner/release/apk/*.apk
```

## Dev loop (live reload on device)
```bash
dx serve --platform android
```

## Platform notes baked into the code
- `src/main.rs` splits the launcher with `#[cfg]`: desktop gets window builder +
  native-menu suppression; Android skips both (wry fills the activity).
- TLS is **rustls** (reqwest `default-features = false, rustls-tls`) — no system
  OpenSSL on Android, and desktop behavior is unchanged.
- Data dir: `ESL_DATA_DIR` env override → `dirs::data_local_dir()` →
  `HOME/.local/share` → `./data` (Android cwd is the app files dir).
- rusqlite `bundled` compiles SQLite from source per-target (cc + NDK clang).
- `dx` injects debug `.env` vars through the dioxus session cache on Android.
