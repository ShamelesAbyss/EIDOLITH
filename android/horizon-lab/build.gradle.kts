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

android {
    namespace = "com.shamelessabyss.eidolith.horizonlab"
    compileSdk = 35
    ndkVersion = "27.2.12479018"

    defaultConfig {
        applicationId = "com.shamelessabyss.eidolith.horizonlab"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0-horizon-lab"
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
