// SPDX-License-Identifier: Apache-2.0
plugins {
    id("com.android.application") version "8.9.3"
    kotlin("android") version "2.1.21"
}
val abi = providers.gradleProperty("ruptureAbi").orElse("arm64-v8a").get()
require(abi == "arm64-v8a" || abi == "x86_64")
val archive = providers.gradleProperty("ruptureRustLib").map { file(it) }.get()
require(archive.isFile && archive.length() > 0)
android {
    namespace = "com.shamelessabyss.eidolith.rupture"
    compileSdk = 35
    ndkVersion = "27.2.12479018"
    defaultConfig {
        applicationId = "com.shamelessabyss.eidolith.rupture"
        minSdk = 26
        targetSdk = 35
        versionCode = 100
        versionName = "0.1.0"
        ndk { abiFilters += abi }
        externalNativeBuild.cmake.arguments += "-DRUPTURE_RUST_LIB=${archive.invariantSeparatorsPath}"
    }
    buildTypes.getByName("release") { isMinifyEnabled = false }
    externalNativeBuild.cmake {
        path = file("src/main/cpp/CMakeLists.txt")
        version = "3.22.1"
    }
    packaging.jniLibs.useLegacyPackaging = false
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}
kotlin { compilerOptions.jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17 }
