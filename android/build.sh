#!/bin/bash
# Makes the Android app (one APK with the browser game inside). No Gradle needed.
# Needs: java, aapt, zipalign, apksigner, d8.jar and an android.jar.
#   ANDROID_JAR  android.jar for compiling (API 28 or newer)    AAPT_JAR  android.jar for aapt
#   D8_JAR       d8.jar from build-tools, or r8.jar             WWW       folder made by web/app.sh
#   KEYSTORE, KEY_ALIAS, KEY_PASS_FILE   the signing key (private, never in this repository)
set -e
cd "$(dirname "$0")"
: "${AAPT_JAR:=$ANDROID_JAR}"
rm -rf build && mkdir -p build/assets build/cls build/dex res/mipmap-xxxhdpi
cp -r "$WWW" build/assets/game
cp ../docs/birdfind-192.png res/mipmap-xxxhdpi/icon.png
javac -source 8 -target 8 -nowarn -cp "$ANDROID_JAR" -d build/cls src/art/pureeye/grandbirdfind/Main.java
java -cp "$D8_JAR" com.android.tools.r8.D8 --min-api 24 --lib "$ANDROID_JAR" --output build/dex $(find build/cls -name '*.class')
aapt package -f -M AndroidManifest.xml -S res -A build/assets -I "$AAPT_JAR" -F build/u.apk
(cd build/dex && zip -q -j ../u.apk classes.dex)
zipalign -f -p 4 build/u.apk build/a.apk
apksigner sign --ks "$KEYSTORE" --ks-key-alias "$KEY_ALIAS" --ks-pass "file:$KEY_PASS_FILE" --min-sdk-version 24 --out build/Grand-Bird-Find-Android.apk build/a.apk
apksigner verify build/Grand-Bird-Find-Android.apk && ls -la build/Grand-Bird-Find-Android.apk
