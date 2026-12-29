import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.kotlinMultiplatform)
    alias(libs.plugins.androidMultiplatformLibrary)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.composeCompiler)
}

kotlin {
    listOf(
        iosArm64(),
        iosSimulatorArm64()
    ).forEach { iosTarget ->
        iosTarget.binaries.framework {
            baseName = "Shared"
            isStatic = true
        }
    }
    jvm()
    android {
        namespace = "org.ciphermath.app.shared"
        compileSdk {
            version = release(libs.versions.android.compileSdk.get().toInt()) {
                minorApiLevel = libs.versions.android.compileSdkMinor.get().toInt()
            }
        }
        minSdk = libs.versions.android.minSdk.get().toInt()
        compilerOptions {
            jvmTarget = JvmTarget.JVM_11
        }
        androidResources {
            enable = true
        }
        withHostTest {
            isIncludeAndroidResources = true
        }
        withDeviceTestBuilder {
            sourceSetTreeName = "test"
        }.configure {
            instrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        }
    }
    sourceSets {
        androidMain.dependencies {
            implementation(libs.compose.uiToolingPreview)
            implementation(libs.compose.uiTooling)
        }
        commonMain.dependencies {
            implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.9.0")
            implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0")
            implementation(libs.compose.runtime)
            implementation(libs.compose.foundation)
            implementation(libs.compose.material3)
            implementation(libs.compose.ui)
            implementation(libs.compose.components.resources)
            implementation(libs.compose.uiToolingPreview)
            implementation(libs.androidx.lifecycle.viewmodelCompose)
            implementation(libs.androidx.lifecycle.runtimeCompose)
        }
        commonTest.dependencies {
            implementation(libs.kotlin.test)
        }
        jvmTest.dependencies {
            implementation("org.jetbrains.compose.ui:ui-test-junit4:1.13.0")
        }
        getByName("androidDeviceTest").dependencies {
            implementation(libs.androidx.testRunner)
        }
    }
}

dependencies {
    androidRuntimeClasspath(libs.compose.uiTooling)
}

val rustRoot = rootDir.parentFile
kotlin {
    sourceSets {
        jvmMain { kotlin.srcDir("src/javaBridge/kotlin") }
        androidMain { kotlin.srcDir("src/javaBridge/kotlin") }
    }
    targets.withType<org.jetbrains.kotlin.gradle.plugin.mpp.KotlinNativeTarget>().configureEach {
        val target = if (name == "iosArm64") "aarch64-apple-ios" else "aarch64-apple-ios-sim"
        val buildRust = tasks.register<Exec>("rust" + name.replaceFirstChar { it.uppercaseChar() }) {
            workingDir(rustRoot)
            commandLine("cargo","build","--locked","--release","-p","ciphermath-ffi","--target",target)
        }
        val interop = compilations.getByName("main").cinterops.create("ciphermath") {
            includeDirs(rustRoot.resolve("core/ciphermath-ffi"))
            extraOpts("-libraryPath",rustRoot.resolve("target/$target/release").absolutePath)
        }
        tasks.named(interop.interopProcessingTaskName).configure { dependsOn(buildRust) }
    }
}
tasks.withType<Test>().configureEach {
    dependsOn(":rustDesktop")
    systemProperty("java.library.path",rustRoot.resolve("target/release").absolutePath)
}
