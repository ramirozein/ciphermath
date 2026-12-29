package org.ciphermath.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedListItem
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.unit.dp

private val categories = listOf("All", "Images", "Security", "Development")

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun DirectoryPane(
    tools: List<Tool>,
    matches: Set<String>,
    query: String,
    category: String,
    selected: Tool?,
    wide: Boolean,
    focus: FocusRequester,
    onQuery: (String) -> Unit,
    onCategory: (String) -> Unit,
    onSelect: (Tool) -> Unit,
    onReset: () -> Unit,
) {
    val visible = tools.filter { it.id in matches }
    Column(
        (if (wide) Modifier.width(360.dp) else Modifier.fillMaxWidth())
            .fillMaxHeight()
            .padding(horizontal = 16.dp, vertical = 12.dp),
    ) {
        OutlinedTextField(
            value = query,
            onValueChange = { if (it.length <= 100) onQuery(it) },
            label = { Text("Search tools") },
            leadingIcon = { Icon(AppIcons.search, contentDescription = null) },
            singleLine = true,
            modifier = Modifier.fillMaxWidth().focusRequester(focus),
        )
        FlowRow(
            Modifier.fillMaxWidth().padding(vertical = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            categories.forEach { option ->
                FilterChip(
                    selected = category == option,
                    onClick = { onCategory(option) },
                    label = { Text(option) },
                )
            }
        }
        LazyColumn(
            Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap),
            contentPadding = PaddingValues(bottom = 8.dp),
        ) {
            if (visible.isEmpty()) {
                item {
                    Column(Modifier.padding(vertical = 16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text("No matching tools", style = MaterialTheme.typography.titleMedium)
                        Text(
                            "Try another search or category.",
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        TextButton(onClick = onReset) { Text("Reset filters") }
                    }
                }
            }
            itemsIndexed(visible, key = { _, tool -> tool.id }) { index, tool ->
                SegmentedListItem(
                    selected = selected?.id == tool.id,
                    onClick = { onSelect(tool) },
                    shapes = ListItemDefaults.segmentedShapes(index, visible.size),
                    leadingContent = { Icon(toolIcon(tool.id), contentDescription = null) },
                    supportingContent = { Text(tool.description) },
                    trailingContent = { Icon(AppIcons.chevronRight, contentDescription = null) },
                    colors = ListItemDefaults.segmentedColors(
                        containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                    ),
                ) { Text(tool.name) }
            }
        }
        Text(
            "Your files stay on this device.",
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(top = 12.dp),
        )
    }
}

@Composable
internal fun Choices(options: List<String>, active: String, choose: (String) -> Unit) {
    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        options.forEach { option ->
            FilterChip(
                selected = active == option,
                onClick = { choose(option) },
                label = { Text(option.replaceFirstChar { it.uppercase() }) },
            )
        }
    }
}
