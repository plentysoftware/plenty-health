# screens-rust-small-phone: success

- commit: b9a5968e5b597554d6ed2d8ed0388851b442abbd
- ref: rust
- run: https://github.com/plentysoftware/plenty-health/actions/runs/49917091855
- time: 2026-12-16T22:24:41Z

## Errors
```
```
## End of the log
```
   Compiling plenty-shell v0.28.0 (/home/runner/work/plenty-health/plenty-health/plenty-core/crates/plenty-shell)
    Finished `release` profile [optimized] target(s) in 4m 22s
     Copying libraries to /home/runner/work/plenty-health/plenty-health/crates/app/jniLibs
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
> Task :app:processDebugNavigationResources
> Task :shell:generateDebugResources
> Task :shell:packageDebugResources
> Task :app:javaPreCompileDebug
> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :shell:javaPreCompileDebug
> Task :shell:parseDebugLocalResources
> Task :shell:mergeDebugAssets
> Task :app:parseDebugLocalResources
> Task :app:mergeDebugAssets
> Task :app:compressDebugAssets
> Task :app:generateDebugRFile
> Task :shell:generateDebugRFile
> Task :shell:compileDebugKotlin NO-SOURCE

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell:bundleLibCompileToJarDebug
> Task :app:generateDebugGlobalSynthetics
> Task :app:compileDebugKotlin NO-SOURCE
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

> Task :shell:processDebugManifest
/home/runner/work/plenty-health/plenty-health/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:81:9-82:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:81 to replace other declarations but no other declaration present

> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/plenty-health/plenty-health/android/app/src/main/AndroidManifest.xml:51:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-health/plenty-health/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:mergeDebugNativeLibs

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_health.so. Run with --info option to learn more.

> Task :app:processDebugResources
> Task :app:mergeExtDexDebug
> Task :app:validateSigningDebug
> Task :app:mergeLibDexDebug
> Task :app:dexBuilderDebug
> Task :app:writeDebugAppMetadata
> Task :app:mergeProjectDexDebug
> Task :app:writeDebugSigningConfigVersions
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:checkDebugAarMetadata
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for arm64-v8a.
There are no .so files available to package in the APK for armeabi-v7a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797459246470.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-health/plenty-health/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 27s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
made-up person seeded and screenshots allowed (files/rust: 2 files)
24 screenshots, 0 problems: out/report.md
```
