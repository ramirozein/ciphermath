package org.ciphermath.app

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.v2.runComposeUiTest
import androidx.compose.ui.unit.dp
import kotlin.test.Test

private object TestFiles : DeviceFiles {
    override fun choose(limit: Int, receive: (Document) -> Unit) {}
    override fun save(document: Document) {}
}

@OptIn(ExperimentalTestApi::class)
class AppUiTest {
    @Test
    fun directoryHashConverterAndValidation() = runComposeUiTest {
        setContent {
            Box(Modifier.size(1100.dp, 800.dp)) { App(TestFiles) }
        }
        onNodeWithText("Work locally.").assertIsDisplayed()
        onNodeWithText("Your files stay on this device.").assertIsDisplayed()
        onAllNodesWithText("Hash Generator")[0].performClick()
        onAllNodesWithText("Generate and verify SHA-2 hashes for text and files.")[0].assertIsDisplayed()
        onNode(hasText("Text") and hasSetTextAction()).performTextInput("abc")
        onAllNodesWithText("Generate").fetchSemanticsNodes().let { nodes ->
            onAllNodesWithText("Generate")[nodes.lastIndex].performClick()
        }
        waitUntil(timeoutMillis = 5_000) {
            onAllNodesWithText("Digest", substring = true).fetchSemanticsNodes().isNotEmpty()
        }
        onNodeWithText("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", substring = true).assertIsDisplayed()
        onNodeWithText("Copy").assertIsDisplayed()

        onAllNodesWithText("Image Converter")[0].performClick()
        onNodeWithText("Convert").performClick()
        waitUntil(timeoutMillis = 5_000) {
            onAllNodesWithText("Select a file first.").fetchSemanticsNodes().isNotEmpty()
        }
        onNodeWithText("Select a file first.").assertIsDisplayed()

        onNode(hasText("Search tools") and hasSetTextAction()).performTextReplacement("Password Generator")
        onNodeWithText("Generate a secure random password with the length and characters you choose.").performClick()
        onNodeWithText("Password length").performTextReplacement("0")
        onAllNodesWithText("Generate").fetchSemanticsNodes().let { nodes ->
            onAllNodesWithText("Generate")[nodes.lastIndex].performClick()
        }
        waitUntil(timeoutMillis = 5_000) {
            onAllNodesWithText("Copy").fetchSemanticsNodes().isEmpty()
        }
    }

    @Test
    fun compactLayoutShowsBackNavigation() = runComposeUiTest {
        setContent {
            Box(Modifier.size(400.dp, 800.dp)) { App(TestFiles) }
        }
        onAllNodesWithText("Hash Generator")[0].performClick()
        onNodeWithContentDescription("All tools").assertIsDisplayed()
        onAllNodesWithText("Hash Generator")[0].assertIsDisplayed()
        onNodeWithContentDescription("All tools").performClick()
        onNodeWithText("Search tools").assertIsDisplayed()
    }

    @Test
    fun emptySearchCanResetFilters() = runComposeUiTest {
        setContent {
            Box(Modifier.size(1100.dp, 800.dp)) { App(TestFiles) }
        }
        onNodeWithText("Search tools").performTextInput("zzzz-no-tool")
        onNodeWithText("No matching tools").assertIsDisplayed()
        onNodeWithText("Reset filters").performClick()
        onAllNodesWithText("Image Converter")[0].assertIsDisplayed()
    }
}
