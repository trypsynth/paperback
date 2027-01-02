package dev.paperback.android.ui.components

import androidx.compose.material3.FilterChip
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import dev.paperback.android.t

/** Always reported halfway, so a swipe can go round past the last version. */
private const val MIDDLE = 50f

private val RANGE = 0f..100f

private const val STEPS = 99

/** Which of a book's versions is read, which a TalkBack swipe steps through and a tap opens the list of. */
@Composable
fun VersionControl(version: String, onStep: (forward: Boolean) -> Unit, onOpenList: () -> Unit) {
	FilterChip(
		selected = false,
		onClick = onOpenList,
		label = { Text(version) },
		modifier = Modifier.clearAndSetSemantics {
			// TRANSLATORS: Screen reader label for the Listen screen's control showing, and changing, which version of the book is read, such as which translation in a Bible that holds several
			contentDescription = t("Version")
			stateDescription = version
			progressBarRangeInfo = ProgressBarRangeInfo(MIDDLE, RANGE, STEPS)
			setProgress { target ->
				if (target != MIDDLE) onStep(target > MIDDLE)
				true
			}
			// TRANSLATORS: TalkBack action on the Listen screen's version control, which opens the list of the book's versions
			onClick(label = t("Select version")) {
				onOpenList()
				true
			}
		}
	)
}
