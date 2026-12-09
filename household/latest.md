# household: success

- commit: 3b775b6ab3ee872e5f9dcf518b66265a17a53662
- ref: main
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/48325205057
- time: 2026-12-09T17:54:51Z

## Errors
```
```
## End of the log
```
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:57:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ConnectPage.kt:221:37 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsFile.kt:247:25 'when' expression over a subject of type 'Any?' is not exhaustive. Add a 'null' or 'else' branch.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:489:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:574:13 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyEverything.kt:590:26 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyTransferActivity.kt:333:52 Condition is always 'true'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/sync/SyncCore.kt:284:33 Unnecessary non-null assertion (!!) on a non-null receiver of type 'Pair<String, FileRef>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/theme/PlentyRegion.kt:84:45 'constructor(p0: String!, p1: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/ui/PlentyUi.kt:436:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:155:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:156:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:344:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:366:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:426:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileDebugJavaWithJavac
> Task :plenty-apps:commons:compressDebugJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToDirDebug

> Task :app:compileFossDebugKotlin
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/app/src/main/kotlin/org/plentysoftware/connect/app/AppPageActivity.kt:114:19 Unnecessary non-null assertion (!!) on a non-null receiver of type 'ConnectFamily.Status'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/app/src/main/kotlin/org/plentysoftware/connect/app/AppPageActivity.kt:116:112 Unnecessary non-null assertion (!!) on a non-null receiver of type 'ConnectFamily.Status'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/app/src/main/kotlin/org/plentysoftware/connect/app/AppPageActivity.kt:124:51 Unnecessary non-null assertion (!!) on a non-null receiver of type 'ConnectFamily.Status'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/app/src/main/kotlin/org/plentysoftware/connect/app/AppPageActivity.kt:127:53 Unnecessary non-null assertion (!!) on a non-null receiver of type 'ConnectFamily.Status'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/app/src/main/kotlin/org/plentysoftware/connect/app/JoinQr.kt:167:18 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/app/src/main/kotlin/org/plentysoftware/connect/app/SignInActivity.kt:35:50 Unnecessary non-null assertion (!!) on a non-null receiver of type 'String'.

> Task :app:compileFossDebugJavaWithJavac
> Task :app:compressFossDebugJavaRes
> Task :app:mergeFossDebugJavaResource
> Task :app:dexBuilderFossDebug
> Task :app:mergeProjectDexFossDebug
> Task :app:mergeLibDexFossDebug
> Task :app:packageFossDebug
> Task :app:createFossDebugApkListingFileRedirect
> Task :app:assembleFossDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_3-1796837570379.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-gallery/plenty-gallery/.household/plenty-connect/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 26s
62 actionable tasks: 62 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
Screen: normal, 1080x2400, text 1x (set up by the workflow)

## Plenty Connect app first

- the Plenty Connect app joined the test household

## light

- Settings > Plenty Connect: opened a new screen
- Settings > Plenty Connect > Sync now: changed something on the page
- Settings > Plenty Connect > Sync in the background, Every 15 minutes: opened a dialog
- Settings > Plenty Connect > About Sync in the background: opened a dialog
- Settings > Plenty Connect > About Encrypted link: opened a dialog
- Settings > Plenty Connect > Sync now, Synced: synced (the row may already read Synced)
- Settings > Plenty Connect > Photos you send to your family (nothing is backed up): changed something on the page
- Settings > Other ways to sync: opened a new screen
- Settings > Other ways to sync > Sync with your other phone, Off: opened a new screen
- Settings > Other ways to sync > Sync with your other phone, Off > Pair a phone: opened a new screen
- Settings > Other ways to sync > Sync with your other phone, Off > About Pair a phone: opened a dialog
- Settings > Other ways to sync > About Sync with your other phone: opened a dialog
- Settings > Other ways to sync > Sync through a folder, Off: opened a new screen
- Settings > Other ways to sync > Sync through a folder, Off > Choose folder, None: opened another app (com.google.android.documentsui)
- Settings > Other ways to sync > Sync through a folder, Off > About Choose folder: opened a dialog
- Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password: opened a dialog
- Settings > Other ways to sync > Sync through a folder, Off > About Lock the sync files: opened a dialog
- Settings > Other ways to sync > About Sync through a folder: opened a dialog
- Settings > Your data: opened a new screen
- Settings > Your data > Choose what to export: opened a dialog
- Settings > Your data > About Choose what to export: opened a dialog
- Settings > Your data > Choose what to import: opened another app (com.google.android.documentsui)
- Settings > Your data > About Choose what to import: opened a dialog
- Settings > Your data > Move to a new phone: opened a new screen
- Settings > Your data > Move to a new phone > Save to a folder: opened a dialog
- Settings > Your data > Move to a new phone > About Save to a folder: opened a dialog
- Settings > Your data > Move to a new phone > Share: opened a dialog
- Settings > Your data > Move to a new phone > About Share: opened a dialog
- Settings > Your data > Move to a new phone > Send to a phone nearby: opened a dialog
- Settings > Your data > Move to a new phone > About Send to a phone nearby: opened a dialog
- Settings > Your data > Move to a new phone > From a file: opened another app (com.google.android.documentsui)
- Settings > Your data > Move to a new phone > About From a file: opened a dialog
- Settings > Your data > Move to a new phone > Scan another phone's code: opened a dialog
- Settings > Your data > Move to a new phone > About Scan another phone's code: opened a dialog
- Settings > Your data > About Move to a new phone: opened a dialog
- Settings > Your data > What's stored: opened a dialog
- Settings > Your data > About What's stored: opened a dialog
- Settings > Recycle bin: opened a new screen
- Settings > Recycle bin > More: opened a new screen
- Settings > Recycle bin > More > Turn off the recycle bin. Deleting is then for good straight away: opened a dialog
- Settings > Recycle bin > More > Viewing photos: opened a new screen
- Settings > Recycle bin > More > Videos and live photos: opened a new screen
- Settings > Recycle bin > More > Editing: opened a new screen
- Settings > Recycle bin > More > Folders and albums: opened a new screen
- Settings > Recycle bin > More > Hidden folders: opened a new screen
- Settings > Recycle bin > More > Notifications: opened a new screen
- Settings > Recycle bin > More > Permissions: opened a new screen
- Settings > Recycle bin > More > Make it yours: opened a new screen
- Settings > Recycle bin > More > Accessibility: opened a new screen
- Settings > Recycle bin > More > Language and region: opened a new screen
- Settings > Recycle bin > More > Format: opened a new screen
- Settings > Recycle bin > More > Privacy and security: opened a new screen
- Settings > Recycle bin > More > Help: opened a new screen
- Settings > Recycle bin > More > About: opened a new screen

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["s1:udNaus-fBjUz5Nw0DRjWt8HwJr4nh_TqaV-CEYWo-7cwqMThO8iS0pqQCrmRIUszI91DhVOo", "dev_cjSJn0Hl.", "on", null]], "records": {}}
- uninstalled and installed again: {"devices": [["s1:udNaus-fBjUz5Nw0DRjWt8HwJr4nh_TqaV-CEYWo-7cwqMThO8iS0pqQCrmRIUszI91DhVOo", "dev_cjSJn0Hl.", "removed", "dev_9SvTczwhk_7A"], ["s1:udNaus-fBjUz5Nw0DRjWt8HwJr4nh_TqaV-CEYWo-7cwqMThO8iS0pqQCrmRIUszI91DhVOo", "dev_9SvTczwh.", "on", null]], "records": {}}
- left and joined again: {"devices": [["s1:udNaus-fBjUz5Nw0DRjWt8HwJr4nh_TqaV-CEYWo-7cwqMThO8iS0pqQCrmRIUszI91DhVOo", "dev_cjSJn0Hl.", "removed", "dev_9SvTczwhk_7A"], ["s1:udNaus-fBjUz5Nw0DRjWt8HwJr4nh_TqaV-CEYWo-7cwqMThO8iS0pqQCrmRIUszI91DhVOo", "dev_9SvTczwh.", "on", null]], "records": {}}
0 problems
```
