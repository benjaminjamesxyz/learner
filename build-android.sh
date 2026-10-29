#!/usr/bin/env bash
# Android build wrapper: dx regenerates the gradle project (with template
# icons/label) on every build, so the launcher res overlay must be re-applied
# and gradle re-run after dx. See android/apply_launcher_res.py.
set -euo pipefail
cd "$(dirname "$0")"

PROFILE="${1:-debug}"           # debug | release
export JAVA_HOME="${JAVA_HOME:-$HOME/.local/jdk-17}"
NAME="Embedded Learner"

dx build --platform android
PY_RES="target/dx/dioxus-app/$PROFILE/android/app/app/src/main/res"
python3 android/apply_launcher_res.py "$PY_RES" "$NAME"

GRADLE_DIR="target/dx/dioxus-app/$PROFILE/android/app"
(cd "$GRADLE_DIR" && ./gradlew "assemble${PROFILE^}" >/dev/null)
echo "apk: $GRADLE_DIR/app/build/outputs/apk/$PROFILE/app-$PROFILE.apk"
