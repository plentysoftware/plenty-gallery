# household-rust: cancelled

- commit: b776e55c4da678cebaca48896d1e6a10fa7aeac5
- ref: rust
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/50378190477
- time: 2026-12-18T20:33:58Z

## Errors
```
```
## End of the log
```
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell:bundleLibRuntimeToDirDebug
> Task :shell:writeDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:checkDebugAarMetadata
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug
> Task :app:mergeDebugResources

> Task :shell:processDebugManifest
/home/runner/work/plenty-gallery/plenty-gallery/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :app:processDebugMainManifest
/home/runner/work/plenty-gallery/plenty-gallery/android/app/src/main/AndroidManifest.xml:30:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-gallery/plenty-gallery/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.USE_FINGERPRINT was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-gallery/plenty-gallery/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:mergeLibDexDebug
> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :app:mergeDebugNativeLibs
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_gallery.so. Run with --info option to learn more.

> Task :app:processDebugResources
> Task :shell:extractDebugAnnotations
> Task :app:dexBuilderDebug
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :app:mergeProjectDexDebug
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :app:mergeExtDexDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for arm64-v8a.
There are no .so files available to package in the APK for armeabi-v7a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797625063983.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-gallery/plenty-gallery/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 39s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
PROBLEM: normal: no Settings button on the main screen (picture 005.png)
walk: normal: Settings › Plenty Connect
walk: normal: Settings › Plenty Connect › Sync now
walk: normal: Settings › Plenty Connect › Sync now, Synced
walk: normal: Settings › Plenty Connect › Sync in the background, Every 15 minutes
walk: normal: Settings › Plenty Connect › Encrypted link, On
walk: normal: Settings › Plenty Connect › Photos you send to your family (nothing is backed up)
walk: normal: Settings › Other ways to sync
walk: normal: Settings › Other ways to sync › Sync with another device, Off
walk: normal: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: normal: Settings › Other ways to sync › Sync through a folder, Off
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: normal: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: normal: Settings › Your data
walk: normal: Settings › Your data › Choose what to export
walk: normal: Settings › Your data › Choose what to import
walk: normal: Settings › Your data › Transfer between devices
walk: normal: Settings › Your data › Transfer between devices › Save to a folder
walk: normal: Settings › Your data › Transfer between devices › Share
walk: normal: Settings › Your data › Transfer between devices › Send to a device nearby
walk: normal: Settings › Your data › Transfer between devices › From a file
walk: normal: Settings › Your data › Favourites, folders and settings. A .json file Plenty Gallery (and 0.20.4) can bring back in
walk: normal: Settings › Your data › Bring in a file. Gallery's own .json, or a .zip of photos from another phone
walk: normal: Settings › Your data › What's stored
walk: normal: Settings › Recycle bin
walk: normal: Settings › Recycle bin › Use the recycle bin
walk: normal: Settings › Recycle bin › Cancel
walk: normal: Settings › Viewing photos
walk: normal: Settings › Viewing photos › Photos across, 4 across
walk: normal: Settings › Viewing photos › Memories. Photos from this day in earlier years
walk: normal: Settings › Viewing photos › Memories
walk: normal: Settings › Viewing photos › Fill the squares
walk: normal: Settings › Viewing photos › Show file names
walk: normal: Settings › Viewing photos › Black behind photos
walk: normal: Settings › Viewing photos › Full brightness for photos
walk: normal: Settings › Viewing photos › Hide the buttons when a photo opens
walk: normal: Settings › Viewing photos › Show details on photos
```
