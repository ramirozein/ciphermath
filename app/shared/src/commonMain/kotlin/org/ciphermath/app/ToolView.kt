package org.ciphermath.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll

import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LoadingIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.toMutableStateMap
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.jsonObject

private val supportedTools = setOf(
    "converter", "qr", "metadata", "steganography", "hash", "password-generator", "password-strength",
    "file-encryption", "signatures", "base64", "file-inspector", "jwt", "encoding", "identifiers",
    "cron", "regex",
)

private fun Tool.defaults() = buildMap {
    put("source", "Text")
    put("protection", "Public")
    put("compression", "Lossless")
    put("format", if (id == "converter") "webp" else "Base64")
    put("kind", "uuid")
    put("count", "1")
    put("length", config.text("defaultLength"))
    put("zone", "UTC")
    put("expression", "*/15 * * * *")
    put("flags", "g")
    config["algorithms"]?.let { put("algorithm", config.strings("algorithms").first()) }
    config["defaultQuality"]?.let { put("quality", it.jsonObject.text("webp")) }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class, ExperimentalLayoutApi::class)
@Composable
internal fun ToolView(
    tool: Tool,
    files: DeviceFiles,
    dropped: Document?,
    handled: () -> Unit,
    compact: Boolean,
    @Suppress("UNUSED_PARAMETER") back: () -> Unit,
) {
    var mode by remember { mutableStateOf(tool.modes.first()) }
    val fields = remember(mode) { tool.defaults().toList().toMutableStateMap() }
    val groups = remember {
        mutableStateListOf<String>().apply {
            if (tool.id == "password-generator") addAll(tool.config.strings("characterGroups"))
        }
    }
    var file by remember { mutableStateOf<Document?>(null) }
    var attachment by remember(mode) { mutableStateOf<Document?>(null) }
    var output by remember(mode) { mutableStateOf<Output?>(null) }
    var error by remember(mode) { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val selected = remember(file) { mutableStateListOf<String>() }
    var metadata by remember(file) { mutableStateOf<JsonArray?>(null) }
    val scroll = rememberScrollState()
    val mixed = tool.id in listOf("hash", "base64") || (tool.id == "signatures" && mode in listOf("Sign", "Verify"))
    val pick = tool.id in listOf("converter", "metadata", "file-encryption", "steganography", "file-inspector") ||
        mode in listOf("Restore", "Read") || (mixed && fields["source"] == "File")

    fun edit(key: String, value: String) {
        if (busy) return
        fields[key] = value
        if (key == "format" && tool.id == "converter" && value != "png") {
            fields["quality"] = tool.config.getValue("defaultQuality").jsonObject.text(value)
        }
        output = null
        error = ""
    }
    fun accept(doc: Document) {
        if (busy) return
        output = null
        error = ""
        if (doc.bytes.size > tool.limit(mode)) {
            error = "This file exceeds the size limit."
            return
        }
        file = doc
        if (mixed) edit("source", "File")
    }
    LaunchedEffect(dropped) {
        dropped?.let {
            if (pick || mixed) accept(it) else error = "Choose a file operation before dropping a file."
            handled()
        }
    }

    @Composable
    fun field(
        key: String,
        label: String,
        lines: Int = 1,
        secret: Boolean = false,
        supporting: String? = null,
        numeric: Boolean = false,
    ) {
        OutlinedTextField(
            value = fields[key].orEmpty(),
            onValueChange = { edit(key, it) },
            label = { Text(label) },
            singleLine = lines == 1,
            minLines = lines,
            maxLines = maxOf(lines, 8),
            enabled = !busy,
            visualTransformation = if (secret) PasswordVisualTransformation() else VisualTransformation.None,
            keyboardOptions = KeyboardOptions(keyboardType = if (numeric) KeyboardType.Number else KeyboardType.Text),
            supportingText = supporting?.let { { Text(it) } },
            modifier = Modifier.fillMaxWidth(),
        )
    }
    @Composable
    fun choice(key: String, options: List<String>) {
        if (options.size in 2..4) ModeSwitch(options, fields[key].orEmpty(), enabled = !busy) { edit(key, it) }
        else Choices(options, fields[key].orEmpty()) { edit(key, it) }
    }
    @Composable
    fun passphrase(confirm: Boolean) {
        val minimum = tool.config.text("minPassphraseLength")
        field(
            "passphrase",
            "Passphrase",
            secret = true,
            supporting = if (confirm && minimum.isNotEmpty()) "Use at least $minimum characters." else null,
        )
        if (confirm) field("confirmation", "Confirm passphrase", secret = true)
    }

    Column(
        Modifier.widthIn(max = 760.dp).fillMaxWidth().verticalScroll(scroll).padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        if (!compact) {
            Text(tool.name, style = MaterialTheme.typography.headlineMediumEmphasized)
        }
        Text(tool.description, color = MaterialTheme.colorScheme.onSurfaceVariant)
        if (tool.id !in supportedTools) {
            Text("This tool is not available in the native app yet.")
            return@Column
        }
        if (tool.modes.size > 1) {
            ModeSwitch(tool.modes, mode, enabled = !busy) {
                if (mode != it) {
                    mode = it
                    if (tool.id != "metadata") file = null
                }
            }
        }
        if (mixed) choice("source", listOf("Text", "File"))
        if (pick) {
            FilePick(
                name = file?.name,
                enabled = !busy,
                onChoose = { files.choose(tool.limit(mode), ::accept) },
            )
            if (mode == "Read" && files.mobile) {
                TextButton(onClick = { files.camera(::accept) }, enabled = !busy) {
                    Icon(AppIcons.camera, contentDescription = null, modifier = Modifier.padding(end = 8.dp))
                    Text("Use camera")
                }
            }
        } else if (mixed || tool.id == "qr") {
            field("content", if (mode == "Decrypt") "Protected QR text" else "Text", 4)
        }
        when (tool.id) {
            "converter" -> {
                choice("format", listOf("webp", "jpeg", "png"))
                if (fields["format"] == "webp") choice("compression", listOf("Lossless", "Lossy"))
                if (fields["format"] == "jpeg" || fields["format"] == "webp" && fields["compression"] == "Lossy") {
                    field("quality", "Quality", supporting = "Enter a value from 1 to 100.", numeric = true)
                }
            }
            "hash" -> {
                choice("algorithm", tool.config.strings("algorithms"))
                if (mode == "Verify") field("expected", "Expected digest", 2)
            }
            "password-generator" -> {
                field("length", "Password length", numeric = true)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    tool.config.strings("characterGroups").forEach { group ->
                        FilterChip(
                            selected = group in groups,
                            onClick = {
                                if (!busy) {
                                    if (!groups.remove(group)) groups.add(group)
                                    output = null
                                }
                            },
                            enabled = !busy,
                            label = { Text(group) },
                        )
                    }
                }
            }
            "file-encryption" -> {
                if (mode == "Encrypt") choice("algorithm", tool.config.strings("algorithms"))
                passphrase(mode == "Encrypt")
            }
            "qr" -> {
                if (mode == "Generate") choice("protection", listOf("Public", "Protected"))
                if (mode == "Decrypt" || fields["protection"] == "Protected") passphrase(mode == "Generate")
            }
            "steganography" -> {
                if (mode == "Hide") field("message", "Secret message", 3)
                passphrase(mode == "Hide")
            }
            "metadata" -> if (mode == "Remove") {
                Text("With no selection, all editable metadata will be removed from the copy.")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    metadata?.forEach {
                        val entry = it.jsonObject
                        val id = entry.text("id")
                        if (entry.text("editable") == "true") {
                            FilterChip(
                                selected = id in selected,
                                onClick = {
                                    if (!busy) {
                                        if (!selected.remove(id)) selected.add(id)
                                        output = null
                                    }
                                },
                                enabled = !busy,
                                label = { Text(entry.text("name") + " · " + entry.text("value")) },
                            )
                        }
                    }
                }
            }
            "signatures" -> {
                if (mode != "Verify") passphrase(mode == "Generate")
                if (mode == "Verify") {
                    field("pem", "Ed25519 public key (PEM)", 3)
                    if (attachment == null) field("signature", "Base64 signature", 2)
                }
                if (mode == "Sign" || mode == "Verify") {
                    OutlinedButton(
                        onClick = {
                            if (attachment != null) attachment = null
                            else files.choose(if (mode == "Sign") 149 else 64) {
                                attachment = it
                                output = null
                            }
                        },
                        enabled = !busy,
                    ) {
                        Text(
                            attachment?.let { "Clear " + it.name }
                                ?: if (mode == "Sign") "Choose encrypted key backup" else "Choose binary signature",
                        )
                    }
                }
            }
            "password-strength" -> field("password", "Password", secret = true)
            "encoding" -> {
                choice("format", listOf("Base64", "Hex", "URL"))
                field("text", "Text", 4)
            }
            "identifiers" -> {
                choice("kind", listOf("uuid", "ulid"))
                field("count", "Count", numeric = true)
            }
            "jwt" -> field("token", "JWT", 4, supporting = "Contents are not verified.")
            "cron" -> {
                field("expression", "Cron expression")
                field("zone", "IANA time zone")
                field("start", "Optional start", supporting = "Use YYYY-MM-DDTHH:mm.")
            }
            "regex" -> {
                field("pattern", "Pattern")
                field("flags", "Flags")
                field("subject", "Test text", 5)
            }
        }
        if (error.isNotEmpty()) {
            Surface(
                modifier = Modifier.fillMaxWidth().semantics { liveRegion = LiveRegionMode.Assertive },
                shape = MaterialTheme.shapes.medium,
                color = MaterialTheme.colorScheme.errorContainer,
            ) {
                Text(
                    error,
                    color = MaterialTheme.colorScheme.onErrorContainer,
                    modifier = Modifier.padding(16.dp),
                )
            }
        }
        Button(
            enabled = !busy,
            onClick = {
                val request = Request(tool, mode, fields.toMap(), file, attachment, groups.toList(), selected.toList())
                busy = true
                output = null
                error = ""
                scope.launch {
                    try {
                        val result = withContext(Dispatchers.Default) { request.run() }
                        output = result
                        result.data["fields"]?.let { if (it is JsonArray) metadata = it }
                        fields.remove("passphrase")
                        fields.remove("confirmation")
                        fields.remove("password")
                    } catch (e: CancellationException) {
                        throw e
                    } catch (e: Exception) {
                        error = e.message ?: "Could not process this input."
                    } finally {
                        busy = false
                    }
                }
            },
            modifier = Modifier.fillMaxWidth(),
        ) { Text(if (busy) "Processing…" else mode) }
        if (busy) {
            Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
                LoadingIndicator()
            }
        }
        output?.let { ResultView(it, files) }
    }
}

@Composable
private fun ModeSwitch(options: List<String>, active: String, enabled: Boolean, choose: (String) -> Unit) {
    SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
        options.forEachIndexed { index, option ->
            SegmentedButton(
                selected = active == option,
                onClick = { choose(option) },
                enabled = enabled,
                shape = SegmentedButtonDefaults.itemShape(index, options.size),
                label = { Text(option.replaceFirstChar { it.uppercase() }) },
            )
        }
    }
}

@Composable
private fun FilePick(name: String?, enabled: Boolean, onChoose: () -> Unit) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        color = MaterialTheme.colorScheme.surfaceContainerLow,
    ) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(name ?: "No file selected", style = MaterialTheme.typography.titleMedium)
            Text(
                if (name == null) "Choose a file from this device." else "Ready to process.",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            OutlinedButton(onClick = onChoose, enabled = enabled) {
                Icon(AppIcons.folderOpen, contentDescription = null, modifier = Modifier.padding(end = 8.dp))
                Text(if (name == null) "Choose file" else "Choose another file")
            }
        }
    }
}
