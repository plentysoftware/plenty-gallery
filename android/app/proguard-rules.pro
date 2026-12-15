# plenty-shell's classes are called from Rust over JNI by name (PlentyMedia, PlentyVideo, PlentyReply, the widget,
# the boot job): never renamed or dropped. The app's own classes are named in the manifest under 0.20.4's names.
-keep class org.plentysoftware.shell.** { *; }
-keep class org.plentysoftware.gallery.** { *; }
-keep class org.plentysoftware.connect.** { *; }
# zxing-android-embedded's ScanContract names androidx.activity's ActivityResultContract, which isn't in the app
# (Plenty Core's shell starts the scanner by intent, never through ScanContract).
-dontwarn androidx.activity.result.contract.ActivityResultContract
