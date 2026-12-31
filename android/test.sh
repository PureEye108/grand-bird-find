#!/bin/bash
# starts the app in the emulator and plays with a finger; pictures go to shots/
mkdir -p shots; A=art.pureeye.grandbirdfind
pic() { adb exec-out screencap -p > shots/android-$1.png; }
adb install android/build/Grand-Bird-Find-Android.apk || exit 1
adb logcat -c; adb shell am start -W -n $A/.Main
sleep 75; pic 1-start
S=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1); H=${S%x*}; W=${S#*x}; echo "$W x $H"
t() { adb shell input tap $((W * $1 / 100)) $((H * $2 / 100)); sleep 4; }
t 36 46; pic 2-language; for i in 1 2 3 4 5 6 7 8 9 10 11 12; do t 90 94; pic 2-next$((i + 10)); done
adb shell input swipe $((W * 13 / 100)) $((H * 78 / 100)) $((W * 13 / 100)) $((H * 60 / 100)) 5000; sleep 2; pic 3-walked
adb shell input keyevent BACK; sleep 4; pic 4-back
adb shell input keyevent HOME; sleep 3; adb shell am start -n $A/.Main; sleep 6; pic 5-again
adb shell pidof $A && echo "PASS android running"
adb logcat -d | grep -iE "chromium|AndroidRuntime|$A" | tail -60 > shots/android-log.txt; exit 0
