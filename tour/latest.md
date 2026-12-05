# tour: failure

- commit: 651ee6b80efdd598da05eff7c780d39e98b52f70
- ref: dev
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/47526922627
- time: 2026-12-05T13:49:26Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Could not determine the dependencies of task ':app:compileFossDebugJavaWithJavac'.
> Could not resolve all dependencies for configuration ':app:fossDebugCompileClasspath'.
   > Could not resolve io.github.anilbeesetti:nextlib-media3ext:1.10.1-0.13.0.
     Required by:
```
## End of the log
```
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
Type-safe project accessors is an incubating feature.

> Configure project :app
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.

> Configure project :plenty-apps:commons
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1796478545908.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-gallery/plenty-gallery/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Could not determine the dependencies of task ':app:compileFossDebugJavaWithJavac'.
> Could not resolve all dependencies for configuration ':app:fossDebugCompileClasspath'.
   > Could not resolve io.github.anilbeesetti:nextlib-media3ext:1.10.1-0.13.0.
     Required by:
         project ':app'
      > Could not resolve io.github.anilbeesetti:nextlib-media3ext:1.10.1-0.13.0.
         > Could not get resource 'https://repo.maven.apache.org/maven2/io/github/anilbeesetti/nextlib-media3ext/1.10.1-0.13.0/nextlib-media3ext-1.10.1-0.13.0.pom'.
            > Could not GET 'https://repo.maven.apache.org/maven2/io/github/anilbeesetti/nextlib-media3ext/1.10.1-0.13.0/nextlib-media3ext-1.10.1-0.13.0.pom'.
               > Received status code 429 from server: Too Many Requests

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 22s
```
