plugins {
    // this is necessary to avoid the plugins to be loaded multiple times
    // in each subproject's classloader
    alias(libs.plugins.androidApplication) apply false
    alias(libs.plugins.androidMultiplatformLibrary) apply false
    alias(libs.plugins.composeMultiplatform) apply false
    alias(libs.plugins.composeCompiler) apply false
    alias(libs.plugins.kotlinJvm) apply false
    alias(libs.plugins.kotlinMultiplatform) apply false
}

val release = java.util.Properties().apply {
    file("Version.xcconfig").reader().use { load(it) }
}
allprojects {
    version = requireNotNull(release.getProperty("MARKETING_VERSION"))
    extra["buildNumber"] = requireNotNull(release.getProperty("CURRENT_PROJECT_VERSION"))
}
val rustRoot = rootDir.parentFile
tasks.register<Exec>("rustDesktop") {
    workingDir(rustRoot)
    commandLine("cargo", "build", "--locked", "--release", "-p", "ciphermath-ffi")
    val userHome = file(System.getProperty("user.home"))
    val cargoHome = System.getenv("CARGO_HOME")?.let(rustRoot::resolve) ?: userHome.resolve(".cargo")
    val sysroot = providers.exec {
        workingDir(rustRoot)
        commandLine("rustc", "--print", "sysroot")
    }.standardOutput.asText.get().trim()
    require(sysroot.isNotEmpty()) { "Failed to locate the Rust toolchain" }

    val flags = System.getenv("CARGO_ENCODED_RUSTFLAGS")?.split('\u001f')
        ?: System.getenv("RUSTFLAGS").orEmpty().split(Regex("\\s+"))
    val remapPaths = listOf(
        "${userHome.absolutePath}=/build/home",
        "${rustRoot.absolutePath}=/build/ciphermath",
        "${cargoHome.absolutePath}=/build/cargo",
        "$sysroot=/build/rust",
    )
    environment(
        "CARGO_ENCODED_RUSTFLAGS",
        (flags.filter(String::isNotEmpty) + remapPaths.map { "--remap-path-prefix=$it" }).joinToString("\u001f"),
    )
}
