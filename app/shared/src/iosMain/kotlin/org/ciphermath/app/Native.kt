@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package org.ciphermath.app

import kotlinx.cinterop.*
import org.ciphermath.nativecore.cm_execute
import org.ciphermath.nativecore.cm_free

internal actual fun nativeExecute(tool: String, options: String, input: ByteArray): ByteArray = memScoped {
    val size = alloc<ULongVar>()
    val bytes = input.usePinned { pinned ->
        cm_execute(tool, options, if (input.isEmpty()) null else pinned.addressOf(0).reinterpret(),
            input.size.toULong(), size.ptr)
    } ?: error("Unable to process this file.")
    try {
        bytes.readBytes(size.value.toInt())
    } finally {
        cm_free(bytes, size.value)
    }
}
