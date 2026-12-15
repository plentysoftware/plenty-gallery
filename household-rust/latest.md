# household-rust: cancelled

- commit: 4675c9de064891534bce90efcf85ace88b5def75
- ref: rust
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/49631655219
- time: 2026-12-15T19:52:02Z

## Errors
```
error: failed to run custom build command for `plenty-gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-gallery/plenty-gallery/crates/app/target/release/build/plenty-gallery/eb58c1dcaf627c74/out/build_script_build` (exit status: 1)
  --- stderr
  error: Cannot convert int to AccessibleRole. Did you mean 'AccessibleRole.tab'?
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1281:42
       |
  1281 |                         accessible-role: tab;
       |                                          ^^^^
--
  error: Cannot convert int to AccessibleRole. Did you mean 'AccessibleRole.tab'?
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1413:42
       |
  1413 |                         accessible-role: tab;
       |                                          ^^^^
  error: The `accessible-role` property must be a constant expression
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1281:42
       |
  1281 |                         accessible-role: tab;
       |                                          ^^^^
  error: The `accessible-role` property must be a constant expression
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1413:42
       |
  1413 |                         accessible-role: tab;
       |                                          ^^^^
```
## End of the log
```
   Compiling rowan v0.17.0
   Compiling libsqlite3-sys v0.35.0
   Compiling parley_engine v0.13.0
   Compiling annotate-snippets v0.12.18
   Compiling swash v0.2.11
   Compiling const-field-offset v0.2.1 (/home/runner/work/_temp/slint/helper_crates/const-field-offset)
   Compiling plenty-crypto v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-crypto)
   Compiling url v2.5.9
   Compiling rayon v1.12.0
   Compiling lyon_extra v1.1.0
   Compiling itertools v0.15.0
   Compiling ndk-sys v0.6.0+11769913
   Compiling iana-time-zone v0.1.65
   Compiling glutin v0.32.3
   Compiling combine v4.6.10
   Compiling strum v0.28.0
   Compiling num_enum v0.7.6
   Compiling android-activity v0.6.1
   Compiling vtable-macro v0.5.2 (/home/runner/work/_temp/slint/helper_crates/vtable/macro)
   Compiling pin-project-internal v1.2.0
   Compiling allocator-api2 v0.2.22
   Compiling rustls v0.23.49
   Compiling smol_str v0.3.7
   Compiling foldhash v0.1.5
   Compiling typed-index-collections v3.5.0
   Compiling cesu8 v1.1.0
   Compiling by_address v1.2.1
   Compiling pin-project v1.2.0
   Compiling hashbrown v0.15.5
   Compiling vtable v0.5.2 (/home/runner/work/_temp/slint/helper_crates/vtable)
   Compiling hashbrown v0.16.1
   Compiling ndk v0.9.0
   Compiling jni v0.21.1
   Compiling chrono v0.4.46
   Compiling plenty-model v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-model)
   Compiling rustls-webpki v0.103.17
   Compiling parley v0.13.0
   Compiling lyon_algorithms v1.0.22
   Compiling taffy v0.15.1
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/_temp/slint/internal/renderers/skia)
   Compiling http v1.6.0
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/_temp/slint/internal/core-macros)
   Compiling constant_time_eq v0.6.2
   Compiling sys-locale v0.3.2
   Compiling pin-weak v1.1.0
   Compiling android-build v0.1.4
   Compiling scopeguard v1.2.0
   Compiling ryu v1.0.23
   Compiling ndk-context v0.1.1
   Compiling android-properties v0.2.2
   Compiling slab v0.4.12
   Compiling getrandom v0.4.4
   Compiling i-slint-core v1.20.0 (/home/runner/work/_temp/slint/internal/core)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/_temp/slint/internal/backends/android-activity)
   Compiling pdf-writer v0.16.0
   Compiling ureq-proto v0.7.2
   Compiling skia-safe v0.157.0
   Compiling clru v0.6.3
   Compiling hashlink v0.10.0
   Compiling webpki-roots v1.0.12
   Compiling accesskit_consumer v0.39.3
   Compiling fallible-iterator v0.3.0
   Compiling utf8-zero v0.8.1
   Compiling fallible-streaming-iterator v0.1.9
   Compiling glow v0.18.0
   Compiling ureq v3.6.0
   Compiling rusqlite v0.37.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-pdf)
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/_temp/slint/internal/backends/selector)
   Compiling plenty-protocol v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-protocol)
   Compiling jiff-tzdb v0.1.10
   Compiling qrcode v0.15.0
   Compiling jiff-core v0.1.8
   Compiling typed-path v0.13.0
   Compiling plenty-ui v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-ui)
   Compiling jiff v0.2.46
   Compiling zip v9.9.0
   Compiling plenty-sync v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-sync)
   Compiling plenty-store v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/_temp/slint/api/rs/build)
   Compiling plenty-photo v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-photo)
   Compiling gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/gallery)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling plenty-gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/app)
   Compiling slint-macros v1.20.0 (/home/runner/work/_temp/slint/api/rs/macros)
   Compiling gallery-logic v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/logic)
   Compiling slint v1.20.0 (/home/runner/work/_temp/slint/api/rs/slint)
   Compiling plenty-shell v0.20.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-shell)
error: failed to run custom build command for `plenty-gallery v0.21.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/app)`

Caused by:
  process didn't exit successfully: `/home/runner/work/plenty-gallery/plenty-gallery/crates/app/target/release/build/plenty-gallery/eb58c1dcaf627c74/out/build_script_build` (exit status: 1)
  --- stderr
  error: Cannot convert int to AccessibleRole. Did you mean 'AccessibleRole.tab'?
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1281:42
       |
  1281 |                         accessible-role: tab;
       |                                          ^^^^
       |
  error: Cannot convert int to AccessibleRole. Did you mean 'AccessibleRole.tab'?
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1413:42
       |
  1413 |                         accessible-role: tab;
       |                                          ^^^^
  error: The `accessible-role` property must be a constant expression
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1281:42
       |
  1281 |                         accessible-role: tab;
       |                                          ^^^^
  error: The `accessible-role` property must be a constant expression
      --> /home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1413:42
       |
  1413 |                         accessible-role: tab;
       |                                          ^^^^
  ["/home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1281: Cannot convert int to AccessibleRole. Did you mean 'AccessibleRole.tab'?", "/home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1413: Cannot convert int to AccessibleRole. Did you mean 'AccessibleRole.tab'?", "/home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1281: The `accessible-role` property must be a constant expression", "/home/runner/work/plenty-gallery/plenty-gallery/crates/app/ui/gallery.slint:1413: The `accessible-role` property must be a constant expression"]
warning: build failed, waiting for other jobs to finish...
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install x86_64-linux-android
```
