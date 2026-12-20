// SPDX-License-Identifier: Apache-2.0
plugins {
    id("com.android.application") version "8.9.3"
    kotlin("android") version "2.1.21"
}
val abi = providers.gradleProperty("eidolithAbi").orElse("arm64-v8a").get()
val rustTarget = when (abi) {
    "arm64-v8a" -> "aarch64-linux-android"
    "x86_64" -> "x86_64-linux-android"
    else -> error("Unsupported EIDOLITH Android ABI: $abi")
}
val archive = rootProject.file("../engine/eidolith-ffi/target/$rustTarget/release/libeidolith_ffi.a")
require(archive.isFile && archive.length() > 0L) { "Missing $archive; run android/tools/build-rust-ffi.sh $abi" }
android {
    namespace = "com.shamelessabyss.eidolith"
    compileSdk = 35
    ndkVersion = "27.2.12479018"
    defaultConfig {
        applicationId = "com.shamelessabyss.eidolith.sample"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0-dev"
        ndk { abiFilters += abi }
        externalNativeBuild {
            cmake { arguments += "-DEIDOLITH_FFI_LIB=${archive.absolutePath.replace('\\', '/')}" }
        }
    }
    externalNativeBuild {
        cmake { path = rootProject.file("../native/CMakeLists.txt"); version = "3.22.1" }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}
kotlin { compilerOptions.jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17 }
