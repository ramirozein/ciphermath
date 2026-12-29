@file:Suppress("DEPRECATION")

package org.ciphermath.app

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonPrimitive
import org.jetbrains.compose.resources.decodeToImageBitmap

private val hiddenKeys = setOf("filename", "fields", "pem")

private fun resultLabel(key: String) = when (key) {
    "digest" -> "Digest"
    "password" -> "Password"
    "result" -> "Result"
    "text" -> "Text"
    "match" -> "Match"
    "valid" -> "Valid"
    "verified" -> "Verified"
    "identifiers" -> "Identifiers"
    "runs" -> "Upcoming runs"
    "length" -> "Length"
    "entropy" -> "Entropy"
    else -> key.replaceFirstChar { it.uppercase() }
}

private fun displayValue(value: JsonElement) = when (value) {
    is JsonPrimitive -> value.content
    else -> Json { prettyPrint = true }.encodeToString(JsonElement.serializer(), value)
}

internal fun resultText(data: JsonObject): String = when {
    data["identifiers"] != null -> data.strings("identifiers").joinToString("\n")
    data["runs"] != null -> data.strings("runs").joinToString("\n")
    else -> data.entries.filter { it.key !in hiddenKeys && it.value !is JsonNull }.joinToString("\n\n") {
        resultLabel(it.key) + "\n" + displayValue(it.value)
    }
}

internal fun copyValue(data: JsonObject, display: String) =
    listOf("password", "digest", "result", "text").firstNotNullOfOrNull { key ->
        data.text(key).takeIf { it.isNotEmpty() }
    } ?: display

@Composable
internal fun ResultView(output: Output, files: DeviceFiles) {
    val data = output.data
    val display = remember(output) { resultText(data) }
    val clipboard = LocalClipboardManager.current
    val scope = rememberCoroutineScope()
    var copied by remember(output) { mutableStateOf(false) }
    fun copy(value: String) {
        clipboard.setText(AnnotatedString(value))
        copied = true
        scope.launch {
            delay(2000)
            copied = false
        }
    }

    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        color = MaterialTheme.colorScheme.surfaceContainerLow,
    ) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text("Result", style = MaterialTheme.typography.titleLargeEmphasized)
            output.file?.let { file ->
                if (file.mime.startsWith("image/")) {
                    val image = remember(file) { runCatching { file.bytes.decodeToImageBitmap() }.getOrNull() }
                    if (image != null) {
                        Image(image, "Processed image", Modifier.fillMaxWidth().heightIn(max = 320.dp))
                    }
                }
                Text(file.name + " · " + file.bytes.size + " bytes", color = MaterialTheme.colorScheme.onSurfaceVariant)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = { files.save(file) }) {
                        Icon(AppIcons.save, contentDescription = null, modifier = Modifier.padding(end = 8.dp))
                        Text("Save file")
                    }
                    if (files.mobile) {
                        TextButton(onClick = { files.share(file) }) {
                            Icon(AppIcons.share, contentDescription = null, modifier = Modifier.padding(end = 8.dp))
                            Text("Share")
                        }
                    }
                }
            }
            if (data.text("pem").isNotEmpty()) {
                OutlinedButton(onClick = {
                    files.save(Document("public.pem", data.text("pem").encodeToByteArray(), "text/plain"))
                }) { Text("Save public key") }
            }
            if (display.isNotEmpty()) {
                SelectionContainer { Text(display) }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { copy(copyValue(data, display)) }) {
                        Icon(AppIcons.copy, contentDescription = null, modifier = Modifier.padding(end = 8.dp))
                        Text(if (copied) "Copied" else "Copy")
                    }
                    if (output.file == null) {
                        OutlinedButton(onClick = {
                            files.save(Document("result.txt", copyValue(data, display).encodeToByteArray(), "text/plain"))
                        }) { Text("Save text") }
                    }
                }
            }
        }
    }
}
