// SPDX-License-Identifier: Apache-2.0
plugins {
    id("com.android.application") version "8.9.3"
    kotlin("android") version "2.1.21"
}

val abi = providers.gradleProperty("horizonAbi").orElse("arm64-v8a").get()
val rustTarget = when (abi) {
    "arm64-v8a" -> "aarch64-linux-android"
    "x86_64" -> "x86_64-linux-android"
    else -> error("Unsupported Horizon Lab ABI: $abi")
}
val defaultLib = rootProject.file("../../engine/eidolith-ffi/target/$rustTarget/release/libeidolith_ffi.a")
val ffiLib = providers.gradleProperty("horizonFfiLib")
    .map { File(it) }
    .orElse(defaultLib)
    .get()
require(ffiLib.isFile && ffiLib.length() > 0L) {
    "Missing $ffiLib; cross-compile eidolith-ffi --features horizon-v2 for $rustTarget"
}

val qaStoreFile = providers.gradleProperty("horizonStoreFile").orNull
val qaStorePass = providers.gradleProperty("horizonStorePass").orNull
val qaKeyAlias = providers.gradleProperty("horizonKeyAlias").orNull
val qaKeyPass = providers.gradleProperty("horizonKeyPass").orNull

android {
    namespace = "com.shamelessabyss.eidolith.horizonlab"
    compileSdk = 35
    ndkVersion = "27.2.12479018"

    signingConfigs {
        if (qaStoreFile != null && qaStorePass != null && qaKeyAlias != null && qaKeyPass != null) {
            create("qa") {
                storeFile = File(qaStoreFile)
                storePassword = qaStorePass
                keyAlias = qaKeyAlias
                keyPassword = qaKeyPass
            }
        }
    }

    defaultConfig {
        applicationId = "com.shamelessabyss.eidolith.horizonlab"
        minSdk = 26
        targetSdk = 35
        versionCode = 3
        versionName = "0.2.1-v0.1.0-release"
        ndk { abiFilters += abi }
        externalNativeBuild {
            cmake {
                arguments += listOf(
                    "-DHORIZON_FFI_LIB=${ffiLib.absolutePath.replace('\\', '/')}",
                    "-DHORIZON_FFI_INCLUDE=${rootProject.file("../../engine/eidolith-ffi/include").absolutePath.replace('\\', '/')}"
                )
            }
        }
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = false
            isShrinkResources = false
            signingConfig = signingConfigs.findByName("qa") ?: signingConfigs.getByName("debug")
        }
    }

    externalNativeBuild {
        cmake {
            path = file("src/main/cpp/CMakeLists.txt")
            version = "3.22.1"
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

kotlin {
    compilerOptions.jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
}
