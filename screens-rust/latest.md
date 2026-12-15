# screens-rust: failure

- commit: 46a03c9ed6943f1d6a223489305a76b2b3a46790
- ref: rust
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/49632251592
- time: 2026-12-15T19:52:35Z

## Errors
```
error: could not compile `plenty-gallery` (lib) due to 3 previous errors
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
## End of the log
```
warning: Environment variable `ANDROID_NDK_HOME = "/usr/local/lib/android/sdk/ndk/30.0.16248370"` doesn't match `ANDROID_NDK_ROOT = "/usr/local/lib/android/sdk/ndk/27.3.13750724"`
    Building x86_64 (x86_64-linux-android)
    Updating crates.io index
     Locking 619 packages to highest compatible versions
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
  Downloaded zlib-rs v0.6.10
   Compiling plenty-crypto v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-crypto)
   Compiling plenty-model v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-model)
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/vendor/accesskit_android-0.9.1)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-pdf v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-pdf)
   Compiling plenty-protocol v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-protocol)
   Compiling plenty-ui v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-ui)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling plenty-sync v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-sync)
   Compiling plenty-store v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-store)
   Compiling plenty-photo v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-photo)
   Compiling gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/gallery)
   Compiling plenty-gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/app)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling gallery-logic v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/logic)
   Compiling plenty-shell v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-shell)
   Compiling plenty-backup v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-backup)
error[E0505]: cannot move out of `path` because it is borrowed
   --> src/editor.rs:608:18
    |
602 |     let path = st.ed.path.clone();
    |         ---- binding `path` declared here
...
605 |     phone.picture(
    |           ------- borrow later used by call
606 |         &path,
    |         ----- borrow of `path` occurs here
607 |         plenty_shell::media::MAX_SIDE,
608 |         Box::new(move |d| {
    |                  ^^^^^^^^ move out of `path` occurs here
...
611 |                 let original = std::fs::read(&path).ok();
    |                                               ---- move occurs due to use in closure
    |
help: consider cloning the value if the performance cost is acceptable
    |
606 |         &path.clone(),
    |              ++++++++

error[E0505]: cannot move out of `source` because it is borrowed
    --> src/editor.rs:1022:18
     |
1016 |     let source = st.ed.v_path.clone();
     |         ------ binding `source` declared here
1017 |     let out2 = out.clone();
1018 |     phone.trim(
     |           ---- borrow later used by call
1019 |         &source,
     |         ------- borrow of `source` occurs here
...
1022 |         Box::new(move |r| {
     |                  ^^^^^^^^ move out of `source` occurs here
...
1031 |                     Ok(()) => match gallery_logic::edits::save_video(phone, &source, &out2) {
     |                                                                              ------ move occurs due to use in closure
     |
help: consider cloning the value if the performance cost is acceptable
     |
1019 |         &source.clone(),
     |                ++++++++

error[E0505]: cannot move out of `path` because it is borrowed
   --> src/extras.rs:295:18
    |
287 |     let Some(path) = st.g.share.first().cloned() else {
    |              ---- binding `path` declared here
...
292 |     phone.picture(
    |           ------- borrow later used by call
293 |         &path,
    |         ----- borrow of `path` occurs here
294 |         plenty_shell::media::MAX_SIDE,
295 |         Box::new(move |d| {
    |                  ^^^^^^^^ move out of `path` occurs here
...
303 |                 let original = std::fs::read(&path).ok();
    |                                               ---- move occurs due to use in closure
    |
help: consider cloning the value if the performance cost is acceptable
    |
293 |         &path.clone(),
    |              ++++++++

For more information about this error, try `rustc --explain E0505`.
error: could not compile `plenty-gallery` (lib) due to 3 previous errors
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
