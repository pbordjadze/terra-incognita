// Terra's Android app: the Kotlin frame (Compose, Material 3) around libterra_android.so (toys/terra-android),
// which build.sh puts in src/main/jniLibs with Terra's data in src/main/assets/data. Same application id as the
// iPhone's bundle id; the version from build.sh (BUILD, like the IPA's).
plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "com.pbordjadze.terraincognita"
    compileSdk = 36
    defaultConfig {
        applicationId = "com.pbordjadze.terraincognita"
        minSdk = 26
        targetSdk = 36
        versionCode = (findProperty("terraBuild") as String?)?.toInt() ?: 1
        versionName = "1.0.${versionCode}"
    }
    buildTypes {
        release {
            isMinifyEnabled = false
            // signed with the debug key until a release key exists: an APK anyone can install from CI
            signingConfig = signingConfigs.getByName("debug")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures { compose = true }
    // the data is read once, copied out of the APK at first launch: stored, not compressed again
    androidResources { noCompress += listOf("png", "jpg", "json", "bin", "ttf", "otf", "wgsl") }
    packaging { jniLibs { useLegacyPackaging = false } }
}

kotlin { compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) } }

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.material3)
    implementation(libs.compose.icons)
    implementation(libs.activity.compose)
    implementation(libs.core)
    implementation(libs.okhttp)
}
