package org.ciphermath.app

import kotlinx.serialization.json.*

internal expect fun nativeExecute(tool: String, options: String, input: ByteArray): ByteArray

data class Document(val name: String, val bytes: ByteArray, val mime: String = "application/octet-stream")

interface DeviceFiles {
    fun choose(limit: Int, receive: (Document) -> Unit)
    fun save(document: Document)
    fun share(document: Document) = save(document)
    val mobile: Boolean get() = false
    fun camera(receive: (Document) -> Unit) {}
}

internal data class Output(val data: JsonObject, val file: Document?)
internal fun JsonObject.text(key: String) = (get(key) as? JsonPrimitive)?.contentOrNull.orEmpty()
internal fun JsonObject.strings(key: String) = getValue(key).jsonArray.map { it.jsonPrimitive.content }

internal fun execute(tool: String, options: JsonObject = buildJsonObject {}, content: ByteArray = byteArrayOf()): Output {
    val buffer = nativeExecute(tool, options.toString(), content)
    try {
        val offset = buffer.indexOf(10)
        require(offset >= 0) { "Invalid response from the local engine." }
        val response = Json.parseToJsonElement(buffer.decodeToString(0, offset)).jsonObject
        response["error"]?.let { throw IllegalArgumentException(it.jsonObject.text("message")) }
        val data = response["data"] as? JsonObject ?: buildJsonObject {}
        val mime = response.text("mime")
        if (mime.isEmpty()) return Output(data, null)
        val name = data.text("filename").ifBlank {
            when (tool) {
                "signatures" -> if (options.text("mode") == "generate") "private.cipherkey" else "signature.sig"
                "converter" -> "converted." + options.text("format")
                else -> "result.bin"
            }
        }
        return Output(data, Document(name, buffer.copyOfRange(offset + 1, buffer.size), mime))
    } finally {
        buffer.fill(0)
    }
}

internal data class Tool(val id: String, val name: String, val description: String, val config: JsonObject) {
    val modes get() = when (id) {
        "hash" -> listOf("Generate", "Verify")
        "file-encryption" -> listOf("Encrypt", "Decrypt")
        "metadata" -> listOf("Inspect", "Remove")
        "base64", "encoding" -> listOf("Encode", "Decode")
        "signatures" -> listOf("Generate", "Restore", "Sign", "Verify")
        "qr" -> listOf("Generate", "Read", "Decrypt")
        "steganography" -> listOf("Hide", "Extract")
        "converter" -> listOf("Convert")
        "file-inspector", "jwt" -> listOf("Inspect")
        "cron" -> listOf("Preview")
        "password-strength" -> listOf("Analyze")
        "regex" -> listOf("Test")
        else -> listOf("Generate")
    }
    fun limit(mode: String): Int {
        val key = when {
            id == "base64" && mode == "Decode" -> "maxDecodeBytes"
            id == "file-encryption" && mode == "Decrypt" -> "maxEncryptedBytes"
            else -> "maxBytes"
        }
        return config.text(key).toIntOrNull() ?: config.text("fileLimitMiB").toInt() * 1048576
    }
}

internal fun loadTools() = execute("settings").data.getValue("pages").jsonArray.map {
    val page = it.jsonObject
    Tool(page.text("path").substringAfterLast('/'), page.text("name"), page.text("description"), page.getValue("props").jsonObject)
}

internal fun searchTools(query: String, category: String): Set<String> {
    val directory = execute("directory", buildJsonObject {
        put("q", query)
        if (category != "All") put("category", category)
    })
    return directory.data.getValue("tools").jsonArray.mapNotNull {
        (it.jsonObject["page"] as? JsonObject)?.text("href")?.substringAfterLast('/')
    }.toSet()
}
