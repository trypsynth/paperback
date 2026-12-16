package dev.paperback.android.ui.dialogs

import androidx.compose.foundation.layout.Row
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import org.junit.Rule
import org.junit.Test

/** An instrumented test because the semantics tree TalkBack reads only exists once the row is composed. */
class TreeRowTitleTest {
	@get:Rule
	val compose = createComposeRule()

	@Test
	fun aRowSaysItsTitleOnlyInItsDescription() {
		// Built as Table of Contents and Elements build their rows: a merged row that describes itself.
		compose.setContent {
			Row(
				modifier = Modifier.semantics(mergeDescendants = true) {
					contentDescription = "II: The Pool of Tears, Level 2"
				}
			) {
				TreeExpandChevron(hasChildren = false, isExpanded = false) {}
				TreeRowTitle(text = "II: The Pool of Tears")
			}
		}

		compose
			.onNodeWithContentDescription("II: The Pool of Tears, Level 2")
			.assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.Text))
		compose.onAllNodesWithText("II: The Pool of Tears", substring = true, useUnmergedTree = true).assertCountEquals(0)
	}
}
