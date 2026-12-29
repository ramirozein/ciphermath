package org.ciphermath.app

import android.content.Intent
import android.graphics.BitmapFactory
import android.graphics.Bitmap
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts.*
import androidx.core.content.FileProvider
import androidx.lifecycle.lifecycleScope
import java.io.File
import kotlinx.coroutines.*

class MainActivity : ComponentActivity(), DeviceFiles {
    override val mobile = true
    private var receive: ((Document) -> Unit)? = null
    private var maximum = 0
    private var saving: Document? = null
    private var photo: File? = null

    private val open = registerForActivityResult(OpenDocument()) { uri ->
        val callback = receive
        receive = null
        val limit = maximum
        if (uri != null && callback != null) perform {
            callback(withContext(Dispatchers.IO) {
                val name = contentResolver.query(uri,arrayOf(OpenableColumns.DISPLAY_NAME),null,null,null)?.use {
                    if (it.moveToFirst()) it.getString(0) else null
                } ?: "input.bin"
                Document(name, read(uri,limit), contentResolver.getType(uri) ?: "application/octet-stream")
            })
        }
    }
    private val create = registerForActivityResult(CreateDocument("application/octet-stream")) { uri ->
        val doc = saving
        saving = null
        if (uri != null && doc != null) perform {
            withContext(Dispatchers.IO) {
                requireNotNull(contentResolver.openOutputStream(uri,"wt")).use { it.write(doc.bytes) }
            }
        }
    }
    private val capture = registerForActivityResult(TakePicture()) { ok ->
        val image = photo
        val callback = receive
        photo = null
        receive = null
        if (image != null) perform {
            try {
                if (ok && callback != null) callback(withContext(Dispatchers.IO) {
                    val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                    BitmapFactory.decodeFile(image.path,options)
                    while (maxOf(options.outWidth,options.outHeight) / options.inSampleSize.coerceAtLeast(1) > 1600)
                        options.inSampleSize = options.inSampleSize.coerceAtLeast(1) * 2
                    options.inJustDecodeBounds = false
                    val bitmap = requireNotNull(BitmapFactory.decodeFile(image.path,options))
                    val stream = java.io.ByteArrayOutputStream()
                    try { check(bitmap.compress(Bitmap.CompressFormat.JPEG,95,stream)) }
                    finally { bitmap.recycle() }
                    Document("camera.jpg",stream.toByteArray(),"image/jpeg")
                })
            } finally { image.delete() }
        }
    }
    private fun read(uri: Uri, limit: Int): ByteArray {
        val output = java.io.ByteArrayOutputStream()
        requireNotNull(contentResolver.openInputStream(uri)).use { stream ->
            val block = ByteArray(65536)
            while (true) {
                val size = stream.read(block)
                if (size < 0) break
                require(output.size() + size <= limit)
                output.write(block,0,size)
            }
        }
        return output.toByteArray()
    }
    private fun perform(action: suspend () -> Unit) {
        lifecycleScope.launch {
            try { action() }
            catch (e: CancellationException) { throw e }
            catch (_: Exception) { Toast.makeText(this@MainActivity,"Cannot access the file or camera. Check permissions and file size.",Toast.LENGTH_LONG).show() }
        }
    }
    override fun choose(limit: Int, receive: (Document) -> Unit) {
        maximum = limit
        this.receive = receive
        open.launch(arrayOf("*/*"))
    }
    override fun save(document: Document) {
        saving = document
        create.launch(document.name)
    }
    private fun uri(file: File) = FileProvider.getUriForFile(this,"$packageName.files",file)
    private val exports get() = File(cacheDir,"exports").apply { mkdirs() }

    override fun camera(receive: (Document) -> Unit) = perform {
        val image = File.createTempFile("capture-", ".jpg",exports)
        photo = image
        this.receive = receive
        capture.launch(uri(image))
    }
    override fun share(document: Document) = perform {
        val path = withContext(Dispatchers.IO) {
            val dir = File(exports, java.util.UUID.randomUUID().toString()).apply { mkdirs() }
            val file = File(dir, File(document.name).name)
            file.writeBytes(document.bytes)
            uri(file)
        }
        val intent = Intent(Intent.ACTION_SEND).setType(document.mime.substringBefore(';'))
            .putExtra(Intent.EXTRA_STREAM,path).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivity(Intent.createChooser(intent,"Share file"))
    }
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        lifecycleScope.launch(Dispatchers.IO) {
            exports.listFiles()?.filter { System.currentTimeMillis()-it.lastModified()>3600000 }?.forEach { it.deleteRecursively() }
        }
        setContent { App(this@MainActivity) }
    }
}
