# build-p2-gallery: success

- commit: 3f29e64fab06ba72c366258b35f89dab1ec9d9db
- ref: p2-gallery
- run: https://github.com/plentysoftware/plenty-gallery/actions/runs/47616784503
- time: 2026-12-06T06:37:20Z

## Errors
```
```
## End of the log
```
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/asynctasks/GetMediaAsynctask.kt:19:5 'constructor<Params : Any!, Progress : Any!, Result : Any!>(): AsyncTask<Params, Progress, Result>' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/asynctasks/GetMediaAsynctask.kt:19:5 'class AsyncTask<Params : Any!, Progress : Any!, Result : Any!> : Any' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/asynctasks/GetMediaAsynctask.kt:22:18 This declaration overrides a deprecated member but is not marked as deprecated itself. Add the '@Deprecated' annotation or suppress the diagnostic.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/asynctasks/GetMediaAsynctask.kt:46:89 Unchecked cast of 'Any' to 'HashMap<String, Long>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/asynctasks/GetMediaAsynctask.kt:63:18 This declaration overrides a deprecated member but is not marked as deprecated itself. Add the '@Deprecated' annotation or suppress the diagnostic.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/asynctasks/GetMediaAsynctask.kt:64:15 'fun onPostExecute(p0: ArrayList<ThumbnailItem>!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/asynctasks/GetMediaAsynctask.kt:70:9 'fun cancel(p0: Boolean): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/databases/GalleryDatabase.kt:33:30 'fun fallbackToDestructiveMigration(): RoomDatabase.Builder<GalleryDatabase>' is deprecated. Replace by overloaded version with parameter to indicate if all tables should be dropped or not.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/databases/GalleryDatabase.kt:55:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/databases/GalleryDatabase.kt:61:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/databases/GalleryDatabase.kt:68:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/databases/GalleryDatabase.kt:78:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/databases/GalleryDatabase.kt:84:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/databases/GalleryDatabase.kt:90:34 The corresponding parameter in the supertype 'Migration' is named 'db'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/dialogs/PickDirectoryDialog.kt:118:9 'fun toggleHideOnScroll(hideOnScroll: Boolean): Unit' is deprecated. This feature is broken for now.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/dialogs/PickDirectoryDialog.kt:220:46 Unchecked cast of 'Any' to 'ArrayList<Directory>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/dialogs/PickDirectoryDialog.kt:226:98 Unchecked cast of 'Any' to 'ArrayList<Directory>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/dialogs/PickDirectoryDialog.kt:232:63 Unchecked cast of 'Any' to 'ArrayList<Directory>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/dialogs/PickMediumDialog.kt:60:11 'fun execute(vararg p0: Void!): AsyncTask<Void!, Void!, ArrayList<ThumbnailItem>!>!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/dialogs/PickMediumDialog.kt:75:65 Unchecked cast of 'Any' to 'ArrayList<ThumbnailItem>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Activity.kt:562:33 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Activity.kt:565:13 'fun getRealMetrics(p0: DisplayMetrics!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Activity.kt:568:13 'fun getMetrics(p0: DisplayMetrics!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Activity.kt:603:37 Only safe (?.) or non-null asserted (!!.) calls are allowed on a nullable receiver of type 'Date?'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Activity.kt:930:29 'static fun with(p0: Activity): RequestManager' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Activity.kt:935:14 'fun into(p0: Int, p1: Int): FutureTarget<Drawable!>!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Activity.kt:961:14 'fun getLatLong(p0: FloatArray!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:517:33 Java type mismatch: inferred type is 'String?', but 'String' was expected.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:560:11 'fun execute(vararg p0: Void!): AsyncTask<Void!, Void!, ArrayList<ThumbnailItem>!>!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:916:49 Unchecked cast of 'Any' to 'ArrayList<Directory>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:986:34 Unchecked cast of 'Any' to 'ArrayList<ThumbnailItem>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:1254:75 Unchecked cast of 'MutableList<ThumbnailItem>' to 'ArrayList<Medium>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:1258:49 Unnecessary non-null assertion (!!) on a non-null receiver of type 'String'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:1259:30 Unnecessary non-null assertion (!!) on a non-null receiver of type 'String'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:1286:24 Unnecessary non-null assertion (!!) on a non-null receiver of type 'String'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Context.kt:1413:59 'enum entry WEBP: Bitmap.CompressFormat' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Player.kt:16:12 This extension is shadowed by a member: 'fun mute(): Unit' defined in 'androidx.media3.common.Player'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/extensions/Player.kt:20:12 This extension is shadowed by a member: 'fun unmute(): Unit' defined in 'androidx.media3.common.Player'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PhotoFragment.kt:127:44 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PhotoFragment.kt:156:29 'fun getSerializable(p0: String?): Serializable?' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PhotoFragment.kt:242:72 Java type mismatch: inferred type is 'String?', but 'String' was expected.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PhotoFragment.kt:346:21 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PhotoFragment.kt:394:34 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PhotoFragment.kt:394:50 'fun getRealMetrics(p0: DisplayMetrics!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PhotoFragment.kt:729:17 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/PlaybackSpeedFragment.kt:45:18 'fun setBackgroundDrawable(p0: Drawable!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/VideoFragment.kt:123:33 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/VideoFragment.kt:176:29 'fun getSerializable(p0: String?): Serializable?' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/VideoFragment.kt:977:55 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/VideoFragment.kt:982:17 'fun getRealMetrics(p0: DisplayMetrics!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/ViewPagerFragment.kt:51:23 Only safe (?.) or non-null asserted (!!.) calls are allowed on a nullable receiver of type 'String?'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/ViewPagerFragment.kt:148:18 'fun getLatLong(p0: FloatArray!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/fragments/ViewPagerFragment.kt:176:31 'fun overridePendingTransition(p0: Int, p1: Int): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/helpers/MediaFetcher.kt:60:77 Unchecked cast of 'Any' to 'HashMap<String, Long>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/helpers/MediaFetcher.kt:60:122 Unchecked cast of 'Any' to 'HashMap<String, Long>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/helpers/MediaFetcher.kt:65:135 Unchecked cast of 'Any' to 'HashMap<String, Long>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/helpers/MediaFetcher.kt:420:59 Java type mismatch: inferred type is 'String?', but 'String' was expected.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/helpers/MediaFetcher.kt:806:26 Unchecked cast of 'ArrayList<Medium>' to 'ArrayList<ThumbnailItem>'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/helpers/PicassoRegionDecoder.kt:20:39 'static fun newInstance(p0: InputStream, p1: Boolean): BitmapRegionDecoder?' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/helpers/PicassoRegionDecoder.kt:24:31 The corresponding parameter in the supertype 'ImageRegionDecoder' is named 'sRect'. This may cause problems when calling this function with named arguments.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/jobs/NewPhotoFetcher.kt:31:28 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/jobs/NewPhotoFetcher.kt:90:50 Unnecessary non-null assertion (!!) on a non-null receiver of type 'Cursor'.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/plenty/HomeActivity.kt:571:22 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/plenty/PlentyEditActivity.kt:147:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/plenty/PlentyEditActivity.kt:148:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/plenty/PlentyVideoEditActivity.kt:112:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/plenty/PlentyVideoEditActivity.kt:113:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/plenty/PlentyVideoEditActivity.kt:1085:9 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-gallery/plenty-gallery/app/src/main/kotlin/org/plentysoftware/gallery/views/MediaSideScroll.kt:35:41 'constructor(): Handler' is deprecated. Deprecated in Java.

> Task :app:compileFossReleaseJavaWithJavac
> Task :app:compileFossDebugJavaWithJavac
> Task :app:compressFossDebugJavaRes
> Task :app:mergeFossDebugJavaResource
> Task :app:dexBuilderFossDebug
> Task :app:bundleFossDebugClassesToRuntimeJar
> Task :app:bundleFossDebugClassesToCompileJar
> Task :app:mergeProjectDexFossDebug
> Task :app:kspFossDebugUnitTestKotlin
> Task :app:mergeFossReleaseGeneratedProguardFiles
> Task :app:compressFossReleaseJavaRes
> Task :app:mergeFossReleaseJavaResource
> Task :app:compileFossDebugUnitTestKotlin
> Task :app:packageFossDebug
> Task :app:createFossDebugApkListingFileRedirect
> Task :app:assembleFossDebug
> Task :app:compileFossDebugUnitTestJavaWithJavac NO-SOURCE
> Task :app:compressFossDebugUnitTestJavaRes
> Task :app:extractFossDebugUnitTestJavaRes
> Task :app:expandFossReleaseArtProfileWildcards
> Task :app:testFossDebugUnitTest
> Task :app:minifyFossReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryFossRelease
> Task :app:compileFossReleaseArtProfile
> Task :app:optimizeFossReleaseResources
> Task :app:packageFossRelease
> Task :app:createFossReleaseApkListingFileRedirect
> Task :app:assembleFossRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/build-1796538737505.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-gallery/plenty-gallery/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 5m 1s
148 actionable tasks: 148 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
<testsuite name="org.plentysoftware.gallery.AlbumSyncTest" tests="7" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.593Z" hostname="ip-10-0-134-129" time="0.051">
<testsuite name="org.plentysoftware.gallery.BinAndSyncTest" tests="2" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.646Z" hostname="ip-10-0-134-129" time="0.015">
<testsuite name="org.plentysoftware.gallery.Edits020Test" tests="5" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.663Z" hostname="ip-10-0-134-129" time="0.004">
<testsuite name="org.plentysoftware.gallery.EditsTest" tests="2" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.669Z" hostname="ip-10-0-134-129" time="0.001">
<testsuite name="org.plentysoftware.gallery.FormatsTest" tests="3" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.672Z" hostname="ip-10-0-134-129" time="0.003">
<testsuite name="org.plentysoftware.gallery.Gallery0200Test" tests="2" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.676Z" hostname="ip-10-0-134-129" time="0.002">
<testsuite name="org.plentysoftware.gallery.MotionTest" tests="6" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.679Z" hostname="ip-10-0-134-129" time="0.029">
<testsuite name="org.plentysoftware.gallery.SaverTest" tests="2" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.709Z" hostname="ip-10-0-134-129" time="0.001">
<testsuite name="org.plentysoftware.gallery.VideoEditTest" tests="3" skipped="0" failures="0" errors="0" timestamp="2026-12-06T06:35:10.711Z" hostname="ip-10-0-134-129" time="0.004">
```
