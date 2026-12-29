#!/usr/bin/env bash
# android-screens.sh <out>: installs the debug APK in <out> on the running emulator and keeps a picture of
# each screen a newcomer meets: Home, the sample, Home with a recent, Sign from its tile, and dark.
. "$(dirname "$0")/lib.sh"
out=$1
adb install -r "$(ls "$out"/*.apk | head -1)"
adb push apps/sample/Sample.pdf "/sdcard/Download/Loan form.pdf" > /dev/null
shot() { sleep "${2:-4}"; adb exec-out screencap -p > "$out/$1.png"; }
# tap <text>: the first thing on screen that says it.
tap() {
  local xy
  adb shell uiautomator dump /sdcard/ui.xml > /dev/null
  xy=$(adb shell cat /sdcard/ui.xml | tr '>' '\n' | grep -F -m1 -e "text=\"$1\"" -e "content-desc=\"$1\"" | sed -E 's/.*bounds="\[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\]".*/\1 \2 \3 \4/')
  [ -n "$xy" ] || { shot "missing-$1" 0; echo "::warning::No \"$1\" on screen"; return 1; }
  # shellcheck disable=SC2086 # four numbers
  set -- $xy
  adb shell input tap $((($1 + $3) / 2)) $((($2 + $4) / 2))
}
home() { adb shell am start -W -n "$ID/reader.app.HomeActivity" > /dev/null; }
home; shot 1-home 8
tap "Try a sample" && shot 2-sample 8
adb shell input keyevent BACK; shot 3-recent
tap Sign && sleep 5 && shot 4-picker 0 && tap "Loan form.pdf" && shot 5-sign 8
adb shell am force-stop "$ID"; adb shell cmd uimode night yes; home; shot 6-system-dark 6
adb logcat -d -b crash > "$out/crashes.txt"
[ ! -s "$out/crashes.txt" ] || { cat "$out/crashes.txt"; die "The app crashed."; }
