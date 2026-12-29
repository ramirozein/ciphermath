package org.ciphermath.app

internal object RustBridge {
    init {
        val resources = System.getProperty("compose.application.resources.dir")
        val file = resources?.let { java.io.File(it, System.mapLibraryName("ciphermath_ffi")) }
        if (file?.isFile == true) System.load(file.absolutePath) else System.loadLibrary("ciphermath_ffi")
    }

    external fun invoke(tool: ByteArray, options: ByteArray, input: ByteArray): ByteArray
}

internal actual fun nativeExecute(tool: String, options: String, input: ByteArray): ByteArray {
    val params = options.encodeToByteArray()
    return try {
        RustBridge.invoke(tool.encodeToByteArray(), params, input)
    } finally {
        params.fill(0)
    }
}
