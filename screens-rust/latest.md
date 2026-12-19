# screens-rust: failure

- commit: 9c5dcfd8aa30a56b7c1c857a768353d1b446e597
- ref: rust
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/50418399309
- time: 2026-12-19T00:41:04Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugNavigationResources' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:debugRuntimeClasspath'.
   > Could not resolve com.google.guava:guava:31.1-android.
     Required by:
         project ':app' > project ':shell' > androidx.health.connect:connect-client:1.1.0
```
## End of the log
```
   Compiling p256 v0.14.0
   Compiling turboshake v0.7.1
   Compiling i-slint-renderer-skia v1.20.0 (/home/runner/work/plenty-gallery/slint/internal/renderers/skia)
   Compiling i-slint-core-macros v1.20.0 (/home/runner/work/plenty-gallery/slint/internal/core-macros)
   Compiling arc-swap v1.9.5
   Compiling encoding_rs v0.8.44
   Compiling nom v8.0.0
   Compiling proc-macro-error-attr3 v3.1.1
   Compiling alloc-no-stdlib v2.0.4
   Compiling i-slint-core v1.20.0 (/home/runner/work/plenty-gallery/slint/internal/core)
   Compiling i-slint-backend-android-activity v1.20.0 (/home/runner/work/plenty-gallery/slint/internal/backends/android-activity)
   Compiling alloc-stdlib v0.2.4
   Compiling zip v9.10.0
   Compiling proc-macro-error3 v3.1.1
   Compiling i18n-embed v0.16.0
   Compiling hpke v0.15.3
   Compiling skia-safe v0.157.0
   Compiling cookie-factory v0.3.3
   Compiling rand v0.10.5
   Compiling pbkdf2 v0.13.0
   Compiling unicode-normalization v0.1.26
   Compiling salsa20 v0.11.0
   Compiling secrecy v0.10.3
   Compiling io_tee v0.1.1
   Compiling bech32 v0.12.0
   Compiling strsim v0.11.1
   Compiling multiversion_no_op v1.0.0
   Compiling unicode-properties v0.1.5
   Compiling plenty-photo v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-photo)
   Compiling core_detect v1.0.0
   Compiling ureq v3.6.0
   Compiling stringprep v0.1.5
   Compiling i18n-embed-fl v0.10.1
   Compiling rusqlite v0.37.0
   Compiling age-core v0.13.0
   Compiling scrypt v0.12.0
   Compiling accesskit_android v0.9.1 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/vendor/accesskit_android-0.9.1)
   Compiling plenty-pdf v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-pdf)
   Compiling brotli-decompressor v5.0.3
   Compiling i-slint-backend-selector v1.20.0 (/home/runner/work/plenty-gallery/slint/internal/backends/selector)
   Compiling plenty-protocol v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-protocol)
   Compiling aes v0.9.4
   Compiling ecb v0.2.1
   Compiling cbc v0.2.1
   Compiling md-5 v0.11.0
   Compiling weezl v0.2.1
   Compiling rangemap v1.9.0
   Compiling plenty-ui v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-ui)
   Compiling lopdf v0.48.0
   Compiling plenty-sync v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-sync)
warning: i-slint-backend-android-activity@1.20.0: ANDROID_BUILD_TOOLS_VERSION environment variable is not set, using '37.0.0'.
   Compiling age v0.13.0
   Compiling plenty-store v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-store)
   Compiling slint-build v1.20.0 (/home/runner/work/plenty-gallery/slint/api/rs/build)
   Compiling md-5 v0.10.6
   Compiling plenty-audio v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-audio)
   Compiling plenty-gallery v0.22.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/app)
   Compiling plenty-privacy v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-privacy)
   Compiling gallery v0.22.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/gallery)
   Compiling slint-macros v1.20.0 (/home/runner/work/plenty-gallery/slint/api/rs/macros)
   Compiling plenty-backup v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-backup)
   Compiling plenty-shell v0.33.0 (/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-shell)
   Compiling slint v1.20.0 (/home/runner/work/plenty-gallery/slint/api/rs/slint)
   Compiling gallery-logic v0.22.0 (/home/runner/work/plenty-gallery/plenty-gallery/crates/logic)
warning: plenty-gallery@0.22.0: The property 'rotation-angle' has been deprecated: Please use 'transform-rotation' instead
warning: plenty-gallery@0.22.0:     --> /home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-ui/ui/plenty.slint:6304:175
warning: plenty-gallery@0.22.0:      |
warning: plenty-gallery@0.22.0: 6304 | ...px; height: 16px; y: (parent.height - self.height) / 2; rotation-angle: 90deg; accessible-role: none; }
warning: plenty-gallery@0.22.0:      |                                                            ^^^^^^^^^^^^^^
warning: plenty-gallery@0.22.0:      |
warning: plenty-gallery@0.22.0: The property 'viewport-height' has been deprecated: Please use 'content-height' instead
warning: plenty-gallery@0.22.0:     --> /home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-ui/ui/plenty.slint:6377:13
warning: plenty-gallery@0.22.0:      |
warning: plenty-gallery@0.22.0: 6377 |             viewport-height: rows.preferred-height;
warning: plenty-gallery@0.22.0:      |             ^^^^^^^^^^^^^^^
    Finished `release` profile [optimized] target(s) in 2m 37s
     Copying libraries to /home/runner/work/plenty-gallery/plenty-gallery/crates/app/jniLibs
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :shell:preBuild UP-TO-DATE
> Task :shell:preDebugBuild UP-TO-DATE
> Task :shell:processDebugNavigationResources
> Task :app:processDebugNavigationResources FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797640831281.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-gallery/plenty-gallery/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugNavigationResources' (registered by plugin 'com.android.internal.application').
> Could not resolve all files for configuration ':app:debugRuntimeClasspath'.
   > Could not resolve com.google.guava:guava:31.1-android.
     Required by:
         project ':app' > project ':shell' > androidx.health.connect:connect-client:1.1.0
      > Could not resolve com.google.guava:guava:31.1-android.
         > Could not get resource 'https://repo.maven.apache.org/maven2/com/google/guava/guava/31.1-android/guava-31.1-android.pom'.
            > Could not GET 'https://repo.maven.apache.org/maven2/com/google/guava/guava/31.1-android/guava-31.1-android.pom'.
               > Received status code 429 from server: Too Many Requests
> There is 1 more failure with an identical cause.

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 18s
4 actionable tasks: 4 executed
```
