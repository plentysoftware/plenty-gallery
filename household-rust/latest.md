# household-rust: cancelled

- commit: bab3e9499a2ca6d73878f5138dc4a6423284e6f6
- ref: rust
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/49655474346
- time: 2026-12-15T21:50:48Z

## Errors
```
```
## End of the log
```
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
     Locking 634 packages to highest compatible versions
      Adding crypto-common v0.1.6 (available: v0.1.7)
      Adding icu_collections v2.3.0 (available: v2.4.0)
      Adding icu_decimal v2.3.0 (available: v2.4.0)
      Adding icu_decimal_data v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback v2.3.0 (available: v2.4.0)
      Adding icu_locale_fallback_data v2.3.0 (available: v2.4.0)
      Adding icu_normalizer v2.3.0 (available: v2.4.0)
      Adding icu_normalizer_data v2.3.0 (available: v2.4.0)
      Adding icu_plurals v2.3.0 (available: v2.4.0)
      Adding icu_plurals_data v2.3.0 (available: v2.4.0)
      Adding icu_properties v2.3.0 (available: v2.4.0)
      Adding icu_properties_data v2.3.0 (available: v2.4.0)
      Adding icu_segmenter v2.3.0 (available: v2.4.0)
      Adding icu_segmenter_data v2.3.0 (available: v2.4.0)
      Adding jiff v0.2.46 (available: v1.1.1)
 Downloading crates ...
  Downloaded extended v0.1.0
  Downloaded md-5 v0.10.6
  Downloaded num-complex v0.4.6
  Downloaded regex-lite v0.1.9
  Downloaded symphonia-format-isomp4 v0.6.1
  Downloaded symphonia-common v0.6.1
  Downloaded symphonia-codec-pcm v0.6.1
  Downloaded symphonia-format-riff v0.6.1
  Downloaded symphonia v0.6.1
  Downloaded symphonia-codec-aac v0.6.1
  Downloaded symphonia-metadata v0.6.1
  Downloaded symphonia-bundle-flac v0.6.1
  Downloaded symphonia-core v0.6.1
  Downloaded symphonia-bundle-mp3 v0.6.1
   Compiling num-traits v0.2.19
   Compiling lazy_static v1.5.1
   Compiling regex-lite v0.1.9
   Compiling plenty-crypto v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-crypto)
   Compiling ndk-sys v0.6.0+11769913
   Compiling ndk v0.9.0
   Compiling plenty-model v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-model)
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/_temp/slint/internal/renderers/skia)
   Compiling extended v0.1.0
   Compiling android-activity v0.6.1
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-pdf)
   Compiling num-complex v0.4.6
   Compiling euclid v0.22.14
   Compiling moxcms v0.8.2
   Compiling symphonia-core v0.6.1
   Compiling lyon_geom v1.0.20
   Compiling lyon_path v1.0.19
   Compiling lyon_algorithms v1.0.22
   Compiling lyon_extra v1.1.0
   Compiling i-slint-common v1.20.0 (/home/runner/work/_temp/slint/internal/common)
   Compiling chrono v0.4.46
   Compiling symphonia-metadata v0.6.1
   Compiling image v0.25.10
   Compiling symphonia-common v0.6.1
   Compiling symphonia-codec-aac v0.6.1
   Compiling symphonia-bundle-flac v0.6.1
   Compiling symphonia-format-isomp4 v0.6.1
   Compiling symphonia-format-riff v0.6.1
   Compiling i-slint-core v1.20.0 (/home/runner/work/_temp/slint/internal/core)
   Compiling symphonia-codec-pcm v0.6.1
   Compiling symphonia-bundle-mp3 v0.6.1
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-protocol v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-protocol)
   Compiling plenty-ui v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-ui)
   Compiling plenty-sync v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-sync)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling symphonia v0.6.1
   Compiling plenty-store v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-store)
   Compiling md-5 v0.10.6
   Compiling plenty-photo v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-photo)
   Compiling gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/gallery)
   Compiling plenty-audio v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-audio)
   Compiling plenty-gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/app)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling gallery-logic v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/logic)
   Compiling plenty-shell v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-shell)
   Compiling plenty-backup v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-backup)
    Finished `release` profile [optimized] target(s) in 1m 41s
     Copying libraries to /home/runner/work/plenty-gallery/plenty-gallery/crates/app/jniLibs
```
