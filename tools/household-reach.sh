#!/usr/bin/env bash
# Before a Household walk: whether the emulator reaches the test household's server (10.0.2.2 is the runner), printed
# into the log. On 18 Dec (run 50382830673) Gallery's join said "Can't reach the server" in both walks while the
# emulator's Wi-Fi showed no connection; this line says next time whether it's the emulator's network or the app.
# It only prints: it never passes or fails the check.
set -u
line=$(adb shell 'printf "GET /api/v1/health HTTP/1.0\r\n\r\n" | nc -w 5 10.0.2.2 18990 2>&1 | head -1' 2>&1 | tr -d '\r')
echo "the emulator to the test server: ${line:-no answer}"
adb shell dumpsys connectivity 2>/dev/null | grep -m3 -E 'Active default network|VALIDATED' | cut -c1-200 || true
exit 0
