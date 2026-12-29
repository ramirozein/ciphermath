package org.ciphermath.app

import kotlinx.serialization.json.*

internal class Request(
    private val tool: Tool,
    private val mode: String,
    private val fields: Map<String, String>,
    private val file: Document?,
    private val attachment: Document?,
    private val groups: List<String>,
    private val selected: List<String>
) {
    private fun value(key: String) = fields[key].orEmpty()
    private fun number(key: String) = value(key).toIntOrNull() ?: error("Enter a whole number for $key.")
    private fun binary(doc: Document?, size: Int) = buildJsonArray {
        require(doc != null && doc.bytes.size == size) { "Choose a $size-byte file." }
        doc.bytes.forEach { add(it.toInt() and 255) }
    }
    private fun JsonObjectBuilder.secret(confirm: Boolean) {
        val phrase = value("passphrase")
        require(phrase.isNotBlank()) { "Enter a passphrase." }
        put("passphrase", phrase)
        if (confirm) {
            require(phrase == value("confirmation")) { "The passphrases do not match." }
            put("confirmation", value("confirmation"))
        }
    }

    fun run(): Output {
        val operation = mode.lowercase()
        val needsFile = when (tool.id) {
            "converter", "metadata", "file-inspector", "file-encryption", "steganography" -> true
            "qr" -> mode == "Read"
            "signatures" -> mode == "Restore" || value("source") == "File"
            else -> value("source") == "File"
        }
        val bytes = if (needsFile) requireNotNull(file) { "Select a file first." }.bytes
            else value("content").encodeToByteArray()
        require(bytes.size <= tool.limit(mode)) { "Input exceeds the size limit." }
        val options = buildJsonObject {
            when (tool.id) {
                "hash" -> {
                    put("mode", operation)
                    put("algorithm", value("algorithm"))
                    if (mode == "Verify") put("expected", value("expected"))
                }
                "base64" -> {
                    put("mode", operation)
                    if (needsFile) put("filename", file?.name)
                }
                "encoding" -> {
                    put("mode", operation)
                    put("format", value("format"))
                    put("text", value("text"))
                }
                "converter" -> {
                    val format = value("format")
                    val lossy = format == "jpeg" || (format == "webp" && value("compression") == "Lossy")
                    put("format", format)
                    put("lossy", lossy)
                    if (lossy) put("quality", value("quality"))
                }
                "metadata" -> {
                    put("mode", operation)
                    if (mode == "Remove") {
                        if (selected.isEmpty()) put("all", true)
                        else put("fields", buildJsonArray { selected.forEach { add(it) } })
                    }
                }
                "file-inspector" -> {
                    put("mode", "inspect")
                    put("filename", file?.name)
                    put("mime", file?.mime)
                }
                "password-generator" -> {
                    put("length", number("length"))
                    put("groups", buildJsonArray { groups.forEach { add(it) } })
                }
                "password-strength" -> put("password", value("password"))
                "identifiers" -> {
                    put("kind", value("kind"))
                    put("count", number("count"))
                }
                "jwt" -> put("token", value("token"))
                "cron" -> {
                    put("expression", value("expression"))
                    put("zone", value("zone"))
                    if (value("start").isNotBlank()) put("start", value("start"))
                }
                "regex" -> for (field in listOf("pattern","flags","subject")) put(field, value(field))
                "file-encryption" -> {
                    put("mode", operation)
                    secret(mode == "Encrypt")
                    if (mode == "Encrypt") put("algorithm", value("algorithm"))
                    else put("filename", file?.name)
                }
                "qr", "steganography" -> {
                    put("mode", operation)
                    if (mode == "Hide") put("message", value("message"))
                    if (mode == "Hide" || value("protection") == "Protected")
                        put("protection", buildJsonObject { secret(true) })
                    if (mode == "Decrypt" || mode == "Extract") secret(false)
                }
                "signatures" -> {
                    put("mode", operation)
                    if (mode != "Verify") secret(mode == "Generate")
                    if (mode == "Sign") put("backup", binary(attachment, 149))
                    if (mode == "Verify") {
                        put("pem", value("pem"))
                        if (attachment != null) put("signature", binary(attachment, 64))
                        else put("signature", value("signature"))
                    }
                }
                else -> error("Unsupported tool.")
            }
        }
        return execute(tool.id, options, bytes)
    }
}
