#!/bin/bash
# starts the app in the emulator and plays with a finger; pictures go to shots/
mkdir -p shots; A=art.pureeye.grandbirdfind
pic() { adb exec-out screencap -p > shots/android-$1.png; }
adb install android/build/Grand-Bird-Learning-Android.apk || exit 1
adb logcat -c; adb shell am start -W -n $A/.Main
sleep 75; pic 1-start
S=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1); H=${S%x*}; W=${S#*x}; echo "$W x $H"
t() { adb shell input tap $((W * $1 / 100)) $((H * $2 / 100)); sleep 4; }
t 64 49; sleep 10; pic 1-note; t 37 47; sleep 6; pic 2-language; t 37 47; sleep 6; pic 2-language2
t 50 26; adb shell input text Mai; sleep 4; pic 2-typed; adb shell input keyevent ENTER; sleep 6; pic 2-name
for i in 11 12 13 14; do t 39 71; t 90 94; pic 2-next$i; done; t 87 88; sleep 5; pic 2-ready; for i in 21 22 23 24 25 26 27 28 29 30; do t 90 94; done; pic 2-play
adb shell input swipe $((W * 13 / 100)) $((H * 78 / 100)) $((W * 13 / 100)) $((H * 60 / 100)) 5000; sleep 2; pic 3-walked
adb shell input keyevent BACK; sleep 4; pic 4-back
adb shell input keyevent HOME; sleep 3; adb shell am start -n $A/.Main; sleep 6; pic 5-again
adb shell am force-stop $A; adb shell am start -n $A/.Main; sleep 60; pic 6-second-start
adb shell pidof $A && echo "PASS android running"
adb logcat -d | grep -iE "chromium|AndroidRuntime|$A" | grep -v "ziparchive\|InputManager\|nativeloader" | tail -200 > shots/android-log.txt; adb logcat -d | grep -E "FATAL|crash|Crash|lowmemory|Killing|GrandBirdFind|died|SIG" | tail -80 > shots/android-crash.txt; exit 0
