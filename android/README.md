# Android build wrapper

Gradle wrapper project for packaging the Android app. Generated once by
`dioxus-cli 0.7.10` (`dx build --platform android --target aarch64-linux-android`)
and committed so the app builds without installing dx (F-Droid buildserver,
other machines). Patches applied on top of the generated template:

- `compileSdk`/`targetSdk`: 34 → 36 (Play Store target-API policy)
- AGP 8.7.0 → 8.9.2 (compileSdk 36 support)
- `versionCode`/`versionName`: kept in sync with the crate version by hand on
  each release (versionCode = major*1000 + minor*100 + patch)

The Rust library is NOT in this repo as a binary: build it with the NDK and
drop it in place (see `scripts/build-fdroid.sh`):

```sh
cargo build --release --target aarch64-linux-android
cp target/aarch64-linux-android/release/libmain.so \
   app/src/main/jniLibs/arm64-v8a/libmain.so
./gradlew :app:assembleRelease
```

To regenerate this project after a dioxus upgrade, run a dx android build and
reapply the patches above; diff against this directory first.
