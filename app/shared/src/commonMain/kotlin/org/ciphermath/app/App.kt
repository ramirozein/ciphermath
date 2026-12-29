package org.ciphermath.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.safeContentPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.VerticalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isMetaPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.unit.dp

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun App(files: DeviceFiles, dropped: Document? = null, onDropHandled: () -> Unit = {}) {
    val tools = remember { loadTools() }
    var current by remember { mutableStateOf<Tool?>(null) }
    var query by remember { mutableStateOf("") }
    var category by remember { mutableStateOf("All") }
    val focus = remember { FocusRequester() }
    val matches = remember(query, category) { searchTools(query, category) }
    CiphermathTheme {
        BoxWithConstraints(Modifier.fillMaxSize().safeContentPadding().imePadding()) {
            val wide = maxWidth >= 840.dp
            val selected = current
            val showDirectory = wide || selected == null
            Scaffold(
                modifier = Modifier.fillMaxSize().onPreviewKeyEvent { event ->
                    when {
                        event.type != KeyEventType.KeyDown -> false
                        event.key == Key.Escape && selected != null -> {
                            current = null
                            true
                        }
                        (event.isCtrlPressed || event.isMetaPressed) && event.key == Key.K && showDirectory -> {
                            focus.requestFocus()
                            true
                        }
                        else -> false
                    }
                },
                topBar = {
                    TopAppBar(
                        title = {
                            Text(
                                if (!wide && selected != null) selected.name else "Ciphermath",
                                style = MaterialTheme.typography.titleLargeEmphasized,
                            )
                        },
                        navigationIcon = {
                            if (!wide && selected != null) {
                                IconButton(onClick = { current = null }) {
                                    Icon(AppIcons.arrowBack, contentDescription = "All tools")
                                }
                            }
                        },
                    )
                },
            ) { padding ->
                Row(Modifier.fillMaxSize().padding(padding)) {
                    if (showDirectory) {
                        DirectoryPane(
                            tools = tools,
                            matches = matches,
                            query = query,
                            category = category,
                            selected = selected,
                            wide = wide,
                            focus = focus,
                            onQuery = { query = it },
                            onCategory = { category = it },
                            onSelect = { current = it },
                            onReset = {
                                query = ""
                                category = "All"
                            },
                        )
                    }
                    if (wide) VerticalDivider()
                    if (selected == null && wide) {
                        Column(
                            Modifier.weight(1f).align(Alignment.CenterVertically).padding(44.dp).widthIn(max = 480.dp),
                            verticalArrangement = Arrangement.spacedBy(16.dp),
                        ) {
                            Text("Work locally.", style = MaterialTheme.typography.displaySmallEmphasized)
                            Text(
                                "Choose a tool to get started. Press Ctrl or ⌘ + K to search.",
                                style = MaterialTheme.typography.bodyLarge,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                            Button(onClick = { current = tools.first() }) { Text("Open Image Converter") }
                        }
                    }
                    if (selected != null) key(selected.id) {
                        Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.TopCenter) {
                            ToolView(selected, files, dropped, onDropHandled, compact = !wide) { current = null }
                        }
                    }
                }
            }
        }
    }
}
