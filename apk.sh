#!/bin/bash
# =============================================================================
# Madify for Android — pure-Rust APK builder (no Gradle, no Kotlin).
#
#   ./apk.sh            build release APK for arm64-v8a (default)
#   ./apk.sh universal  build with 3 ABIs (arm64, armv7, x86_64)
#
# Required environment (override for CI):
#   ANDROID_JAR   platform android.jar
#   BT_DIR        build-tools dir  (aapt2, d8, zipalign, apksigner)
#   NDK_DIR       NDK root         (clang linkers)
#   JAVA_HOME     JDK 17+          (javac, keytool)
# =============================================================================
set -euo pipefail
cd "$(dirname "$0")"

APP_ID="io.github.madriztra.madify"
APP_NAME="Madify"
VERSION_NAME="3.0.0"
VERSION_CODE="3"
ABI="${1:-arm64}"

detect() { # <local-path> <env-name> <description>
  if [ -n "${!2:-}" ] && [ -e "${!2}" ]; then echo "${!2}"; return; fi
  if [ -e "$1" ]; then echo "$1"; return; fi
  echo "error: cannot find $3 (set $2 or place at $1)" >&2; exit 1
}

SDK_LOCAL="${ANDROID_SDK:-$HOME/android-sdk}"
ANDROID_JAR=$(detect "$SDK_LOCAL/platforms/android-34/android.jar" ANDROID_JAR "platform android.jar")
BT_DIR=$(detect "$SDK_LOCAL/build-tools" BT_DIR "Android build-tools (aapt2/d8/zipalign/apksigner)")
# newest build-tools subdir wins
if [ -d "$BT_DIR" ] && [ "$(basename "$BT_DIR")" != "android-14" ]; then
  BT_DIR=$(ls -d "$BT_DIR"/*/ 2>/dev/null | sort -V | tail -1)
fi
NDK_DIR=$(detect "$SDK_LOCAL/ndk" NDK_DIR "Android NDK")
if [ "$(basename "$NDK_DIR")" != "android-ndk-r27c" ] && [ ! -d "$NDK_DIR/toolchains" ]; then
  NDK_DIR=$(ls -d "$NDK_DIR"/*/ 2>/dev/null | sort -V | tail -1)
fi
JAVA_HOME=${JAVA_HOME:-}
command -v javac >/dev/null 2>&1 || export PATH="$JAVA_HOME/bin:$PATH"

API=24
TC="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin"
OUT=out
rm -rf "$OUT"; mkdir -p "$OUT"

# ---------------------------------------------------------------- 1. rust ---
case "$ABI" in
  arm64)     ABIS="aarch64-linux-android"; JNIS="arm64-v8a" ;;
  armv7)     ABIS="armv7-linux-androideabi"; JNIS="armeabi-v7a" ;;
  universal) ABIS="aarch64-linux-android armv7-linux-androideabi x86_64-linux-android"; JNIS="arm64-v8a armeabi-v7a x86_64" ;;
  *) echo "unknown ABI set: $ABI" >&2; exit 1 ;;
esac

for TGT in $ABIS; do
  case "$TGT" in
    aarch64-linux-android)      LNK="$TC/aarch64-linux-android${API}-clang" ;;
    armv7-linux-androideabi)   LNK="$TC/armv7a-linux-androideabi${API}-clang" ;;
    x86_64-linux-android)       LNK="$TC/x86_64-linux-android${API}-clang" ;;
  esac
  echo ">> cargo build --release --target $TGT"
  UP=$(echo "$TGT" | tr 'a-z-' 'A-Z_')
  env "CARGO_TARGET_${UP}_LINKER=$LNK" cargo build --release --target "$TGT"
done

# ---------------------------------------------------------------- 2. shim ---
echo ">> compiling generated JNI shim (javac -> d8, incl. androidx.webkit for profiles)"
SHIM_DIR=$(find target -path "*build/madify*/out/shim" -type d 2>/dev/null | grep release | tail -1)
[ -n "$SHIM_DIR" ] || { echo "error: shim not found (run cargo build first)" >&2; exit 1; }
mkdir -p "$OUT/classes"
find "$SHIM_DIR" -name '*.java' > "$OUT/shim.sources"
javac --release 8 -cp "$ANDROID_JAR" -d "$OUT/classes" @"$OUT/shim.sources" 2>/dev/null \
  || javac -source 8 -target 8 -cp "$ANDROID_JAR" -d "$OUT/classes" @"$OUT/shim.sources"
"$BT_DIR/d8" --release --lib "$ANDROID_JAR" --output "$OUT" --min-api $API \
  libs/webkit-classes.jar $(find "$OUT/classes" -name '*.class')

# ----------------------------------------------------------------- 3. apk ---
echo ">> aapt2 package"
"$BT_DIR/aapt2" compile --dir res -o "$OUT/res.zip"
"$BT_DIR/aapt2" link -o "$OUT/base.apk" -I "$ANDROID_JAR" --manifest AndroidManifest.xml \
  -R "$OUT/res.zip" -A assets \
  --min-sdk-version $API --target-sdk-version 34 \
  --version-code "$VERSION_CODE" --version-name "$VERSION_NAME" \
  --auto-add-overlay

for TGT in $ABIS; do
  case "$TGT" in
    aarch64-linux-android)    J="arm64-v8a" ;;
    armv7-linux-androideabi)  J="armeabi-v7a" ;;
    x86_64-linux-android)     J="x86_64" ;;
  esac
  mkdir -p "$OUT/lib/$J"
  cp "target/$TGT/release/libmadify.so" "$OUT/lib/$J/"
done

echo ">> packaging"
(cd "$OUT" && zip -q -X base.apk classes.dex)
for J in $JNIS; do
  (cd "$OUT" && zip -q -X -0 base.apk "lib/$J/libmadify.so")   # .so stored uncompressed
done

# ---------------------------------------------------------------- 4. sign ---
KS="keystore/madify.keystore"
mkdir -p keystore
if [ ! -f "$KS" ]; then
  echo ">> generating release keystore"
  keytool -genkeypair -keystore "$KS" -alias madify -keyalg RSA -keysize 2048 -validity 10000 \
    -storepass madify-signing -keypass madify-signing \
    -dname "CN=Madify, OU=Madify for Android, O=Madify, C=US" >/dev/null 2>&1
fi
"$BT_DIR/zipalign" -p -f 4 "$OUT/base.apk" "$OUT/aligned.apk"
FINAL="$OUT/${APP_NAME}-v${VERSION_NAME}-${ABI}.apk"
"$BT_DIR/apksigner" sign --ks "$KS" --ks-pass pass:madify-signing --key-pass pass:madify-signing \
  --out "$FINAL" "$OUT/aligned.apk"
"$BT_DIR/apksigner" verify "$FINAL" >/dev/null

# Persist the APK: out/ is scratch, dist/ keeps every built variant.
mkdir -p dist
cp "$FINAL" dist/

echo "=============================================================="
ls -la "$FINAL"
SIZE=$(stat -c%s "$FINAL")
echo "APK size: $SIZE bytes ($((SIZE / 1024)) KB, $((SIZE / 1048576)).$(( (SIZE % 1048576) * 10 / 1048576 )) MB)"
"$BT_DIR/aapt2" dump badging "$FINAL" | head -6
echo "=============================================================="
