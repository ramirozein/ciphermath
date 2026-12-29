import org.jetbrains.compose.desktop.application.dsl.TargetFormat

plugins {
    alias(libs.plugins.kotlinJvm)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.composeCompiler)
}

dependencies {
    implementation(project(":shared"))

    implementation(libs.compose.ui)
    implementation(libs.kotlinx.coroutinesSwing)

    implementation(libs.compose.uiToolingPreview)
}

compose.desktop {
    application {
        mainClass = "org.ciphermath.app.MainKt"

        nativeDistributions {
            targetFormats(TargetFormat.Dmg, TargetFormat.Msi, TargetFormat.Deb, TargetFormat.Rpm)
            packageName = "Ciphermath"
            linux {
                packageName = "ciphermath"
                iconFile.set(rootDir.parentFile.resolve("web/public/images/icon-512.png"))
            }
            macOS {
                bundleID = "org.ciphermath.app"
                System.getenv("MAC_SIGN_IDENTITY")?.let { identityName ->
                    signing {
                        sign.set(true)
                        identity.set(identityName)
                    }
                }
            }
            windows { upgradeUuid = "071ba930-11c6-475d-a7f0-598affbc3c2e" }
            appResourcesRootDir.set(layout.buildDirectory.dir("native"))
            packageVersion = project.version.toString()
        }
    }
}

val nativeResources = tasks.register<Copy>("copyRust") {
    dependsOn(":rustDesktop")
    from(rootDir.parentFile.resolve("target/release/" + System.mapLibraryName("ciphermath_ffi")))
    into(layout.buildDirectory.dir("native/common"))
}
tasks.matching { it.name == "prepareAppResources" || it.name == "createDistributable" }.configureEach {
    dependsOn(nativeResources)
}
val libDir = rootDir.parentFile.resolve("target/release").absolutePath
tasks.withType<JavaExec>().configureEach {
    dependsOn(nativeResources)
    systemProperty("java.library.path", libDir)
}
