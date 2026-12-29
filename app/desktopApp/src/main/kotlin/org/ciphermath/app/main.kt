package org.ciphermath.app

import androidx.compose.runtime.*
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.*
import java.awt.Window
import java.awt.datatransfer.DataFlavor
import java.awt.dnd.*
import java.io.File
import java.nio.file.Files
import javax.swing.*
import kotlinx.coroutines.*

private class DesktopFiles(val window: Window, val scope: CoroutineScope) : DeviceFiles {
    fun read(file: File, limit: Int, receive: (Document) -> Unit) {
        scope.launch {
            try {
                receive(withContext(Dispatchers.IO) {
                    require(file.isFile && file.length() <= limit)
                    val bytes = file.inputStream().use { it.readNBytes(limit + 1) }
                    require(bytes.size <= limit)
                    Document(file.name, bytes, Files.probeContentType(file.toPath()) ?: "application/octet-stream")
                })
            } catch (_: Exception) {
                JOptionPane.showMessageDialog(window,"Cannot read this file. Choose a file up to $limit bytes.")
            }
        }
    }

    override fun choose(limit: Int, receive: (Document) -> Unit) {
        val dialog = JFileChooser()
        if (dialog.showOpenDialog(window) == JFileChooser.APPROVE_OPTION) read(dialog.selectedFile, limit, receive)
    }

    override fun save(document: Document) {
        val dialog = JFileChooser().apply { selectedFile = File(document.name).name.let(::File) }
        if (dialog.showSaveDialog(window) != JFileChooser.APPROVE_OPTION) return
        val file = dialog.selectedFile
        if (file.exists() && JOptionPane.showConfirmDialog(window, "Replace ${file.name}?", "Save file",
                JOptionPane.YES_NO_OPTION) != JOptionPane.YES_OPTION) return
        scope.launch {
            try { withContext(Dispatchers.IO) { file.writeBytes(document.bytes) } }
            catch (_: Exception) { JOptionPane.showMessageDialog(window,"Could not save the file.") }
        }
    }
}

fun main() = application {
    Window(onCloseRequest = ::exitApplication, title = "Ciphermath",
        state = rememberWindowState(width = 1120.dp, height = 780.dp)) {
        val scope = rememberCoroutineScope()
        val files = remember { DesktopFiles(window,scope) }
        var dropped by remember { mutableStateOf<Document?>(null) }
        DisposableEffect(window) {
            val target = DropTarget(window, object : DropTargetAdapter() {
                override fun drop(event: DropTargetDropEvent) {
                    if (!event.isDataFlavorSupported(DataFlavor.javaFileListFlavor)) { event.rejectDrop(); return }
                    event.acceptDrop(DnDConstants.ACTION_COPY)
                    val file = (event.transferable.getTransferData(DataFlavor.javaFileListFlavor) as List<*>).firstOrNull() as? File
                    if (file != null) files.read(file, 36 * 1024 * 1024) { dropped = it }
                    event.dropComplete(file != null)
                }
            })
            onDispose { target.component = null }
        }
        App(files, dropped) { dropped = null }
    }
}
