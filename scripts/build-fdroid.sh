#!/usr/bin/env bash
# Build the Android APK the way F-Droid's buildserver does: plain cargo + the
# committed gradle wrapper. No dioxus-cli, no signing config (F-Droid signs
# after building). Locally we sign with the upload key only to install/test.
set -euo pipefail
SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
REPO=$(cd "$SCRIPT_DIR/.." && pwd)               # learner/ repo root
WORKSPACE=$(cd "$REPO/.." && pwd)                # /run/media/simson/Expansion/OMP
cd "$REPO"
NDK=${NDK_HOME:-$HOME/ndk/27.2.12479018}
export JAVA_HOME=$WORKSPACE/java
export ANDROID_HOME=$WORKSPACE/android-sdk
export ANDROID_SDK_ROOT=$ANDROID_HOME
export PATH=$JAVA_HOME/bin:$PATH

TOOLCHAIN=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$TOOLCHAIN/aarch64-linux-android24-clang
export CC_aarch64_linux_android=$TOOLCHAIN/aarch64-linux-android24-clang
export AR_aarch64_linux_android=$TOOLCHAIN/llvm-ar

# 1. Rust library (lib target name "main" → libmain.so). --export-dynamic-symbol
#    exposes the crate-root fn main to dioxus-desktop's mobile.rs dlsym (same
#    rustc-args dx passes on android builds).
RUSTFLAGS="-Clink-arg=-Wl,--export-dynamic-symbol,main" \
  cargo build --release --lib --target aarch64-linux-android

# 2. Drop it where the gradle project expects it
mkdir -p android/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libmain.so \
   android/app/src/main/jniLibs/arm64-v8a/libmain.so

# 3. Gradle packaging (unsigned release APK)
cd android
./gradlew --stop >/dev/null 2>&1 || true
./gradlew --no-daemon ":app:assembleRelease" --console=plain -q

APK=app/build/outputs/apk/release/app-release-unsigned.apk
echo "APK: $(pwd)/$APK"

# 4. Optional local test signing: PASS=<keystore password> ./scripts/build-fdroid.sh --sign
if [[ "${1:-}" == "--sign" ]]; then
  source "$WORKSPACE/signing/.play-signing.env"
  "$ANDROID_HOME/build-tools/36.0.0/apksigner" sign \
    --ks "$WORKSPACE/signing/learner-upload.keystore" \
    --ks-key-alias upload --ks-pass "pass:$KS_PASS" --key-pass "pass:$KS_PASS" \
    --out app-release-signed.apk "$APK"
  echo "SIGNED APK: $(pwd)/app-release-signed.apk"
fi
