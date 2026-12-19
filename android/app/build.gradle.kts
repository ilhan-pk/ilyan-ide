plugins {
    id("com.android.application")
}

android {
    namespace = "com.ilyan.ide"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.ilyan.ide"
        minSdk = 26
        targetSdk = 34
        versionCode = 1
        versionName = "0.1.0"

        // The Rust library (.so) is built beforehand by cargo-ndk in CI
        // and placed into src/main/jniLibs/<abi>/libilyan_ide.so.
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
        debug {
            // Debug APK is the primary distributable from GitHub Actions.
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    // On-device Java compilation/execution for ILYAN IDE projects.
    implementation("org.codehaus.janino:janino:3.1.12")
    // FileProvider for opening generated web previews in the browser.
    implementation("androidx.core:core:1.13.1")
}
