import java.util.Properties

plugins { id("com.android.application") }

// the version: raising VERSION_NAME on main makes a release (.github/workflows/release.yml)
val props = Properties().apply { file("../../gradle.properties").inputStream().use { load(it) } }

android {
    namespace = "org.plentysoftware.health"
    compileSdk = 36
    defaultConfig {
        applicationId = "org.plentysoftware.health"
        minSdk = 26
        targetSdk = 36
        versionCode = props.getProperty("VERSION_CODE").toInt()
        versionName = props.getProperty("VERSION_NAME")
    }
    sourceSets["main"].jniLibs.directories.add("../../crates/app/jniLibs")
    packaging { jniLibs { useLegacyPackaging = false } }
    // one APK per phone processor
    splits {
        abi {
            isEnable = true
            reset()
            include("armeabi-v7a", "x86_64", "arm64-v8a")
            isUniversalApk = false
        }
    }
    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
}

dependencies { implementation(project(":shell")) }

// Each processor's APK gets its own version code: VERSION_CODE × 10, plus 1 (armeabi-v7a), 2 (x86_64) or 3
// (arm64-v8a, nearly every phone), so F-Droid gives an arm64 phone the arm64 APK.
val abiCodes = mapOf("armeabi-v7a" to 1, "x86_64" to 2, "arm64-v8a" to 3)
androidComponents {
    onVariants { variant ->
        variant.outputs.forEach { output ->
            val abi = output.filters
                .find { it.filterType == com.android.build.api.variant.FilterConfiguration.FilterType.ABI }
                ?.identifier
            val extra = abiCodes[abi] ?: return@forEach
            output.versionCode.set(props.getProperty("VERSION_CODE").toInt() * 10 + extra)
        }
    }
}
