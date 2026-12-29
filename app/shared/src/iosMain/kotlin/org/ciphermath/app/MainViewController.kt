@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)
package org.ciphermath.app

import androidx.compose.ui.window.ComposeUIViewController
import kotlinx.cinterop.*
import platform.Foundation.NSData
import platform.Foundation.create

interface FileHost {
    fun pick(limit: Int, camera: Boolean)
    fun export(name: String, data: NSData, share: Boolean)
}

class AppleFiles(private val host: FileHost) : DeviceFiles {
    override val mobile = true
    private var onRead: ((Document) -> Unit)? = null
    override fun choose(limit: Int, receive: (Document) -> Unit) {
        onRead = receive
        host.pick(limit, false)
    }
    override fun camera(receive: (Document) -> Unit) {
        onRead = receive
        host.pick(10_000_000, true)
    }
    fun imported(name: String, data: NSData, mime: String) {
        val bytes = data.bytes?.readBytes(data.length.toInt()) ?: byteArrayOf()
        val callback = onRead
        onRead = null
        callback?.invoke(Document(name,bytes,mime))
    }
    private fun export(document: Document, share: Boolean) {
        val data = document.bytes.usePinned { pinned ->
            NSData.create(bytes = if (document.bytes.isEmpty()) null else pinned.addressOf(0),
                length = document.bytes.size.toULong())
        }
        host.export(document.name, data, share)
    }
    override fun save(document: Document) = export(document,false)
    override fun share(document: Document) = export(document,true)
}

fun MainViewController(files: AppleFiles) = ComposeUIViewController { App(files) }
