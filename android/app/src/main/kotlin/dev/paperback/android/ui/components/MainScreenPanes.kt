package dev.paperback.android.ui.components

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.takeOrElse
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.paperback.android.t
import dev.paperback.android.ui.state.RecentDocumentItem
import dev.paperback.android.ui.state.chapterProgressText
import uniffi.paperback.ChapterProgressFfi
import java.util.Locale
import androidx.compose.foundation.lazy.items as lazyItems

private const val RECENT_DOCUMENTS_PREVIEW_COUNT = 5

@Composable
fun NoDocumentPane(
	recentDocuments: List<RecentDocumentItem>,
	onOpenDocument: (String) -> Unit,
	onRemoveDocument: (String) -> Unit,
	onLocateDocument: (String) -> Unit,
	onShowAllDocuments: () -> Unit
) {
	Column(
		modifier = Modifier.fillMaxSize().padding(16.dp),
		horizontalAlignment = Alignment.CenterHorizontally,
		verticalArrangement = Arrangement.Center
	) {
		if (recentDocuments.isEmpty()) {
			Text(
				// TRANSLATORS: Shown on the main screen when no document is open and there are no recent documents to list
				t("No Documents"),
				style = MaterialTheme.typography.titleLarge,
				modifier = Modifier.padding(bottom = 24.dp)
			)
			return@Column
		}
		Text(
			// TRANSLATORS: Heading above the list of recently opened documents, shown when no document is currently open
			t("Recent Documents"),
			style = MaterialTheme.typography.titleMedium,
			modifier = Modifier.padding(bottom = 8.dp).semantics { heading() }
		)
		LazyColumn(
			modifier = Modifier.weight(1f).fillMaxWidth(),
			contentPadding = PaddingValues(vertical = 8.dp)
		) {
			lazyItems(recentDocuments.take(RECENT_DOCUMENTS_PREVIEW_COUNT)) { recentDoc ->
				RecentDocumentItemRow(
					item = recentDoc,
					showClosedStatus = false,
					onOpen = { onOpenDocument(recentDoc.uri) },
					onRemove = { onRemoveDocument(recentDoc.uri) },
					onLocate = { onLocateDocument(recentDoc.uri) }
				)
			}
		}
		TextButton(
			onClick = onShowAllDocuments,
			modifier = Modifier.padding(top = 8.dp)
		) {
			// TRANSLATORS: Button below the short recent-documents preview that opens the full Recent Documents screen
			Text(t("Show All"))
		}
	}
}

@Composable
fun ReadAloudPane(
	segmentText: String,
	readability: ReadabilityStyle,
	progressPercent: Int?,
	audioTime: String?,
	note: String? = null,
	onEditNote: () -> Unit = {},
	chapterProgress: ChapterProgressFfi?,
	canShowChapterProgress: Boolean,
	onToggleChapterProgress: () -> Unit,
	sleepTimerRemaining: Int?,
	onCancelSleepTimer: () -> Unit
) {
	Column(
		modifier = Modifier.fillMaxSize().padding(24.dp),
		horizontalAlignment = Alignment.CenterHorizontally,
		verticalArrangement = Arrangement.Center
	) {
		// A whole-paragraph segment would run off both ends of a centred column, so the card scrolls past the pane's height.
		Surface(
			modifier = Modifier.fillMaxWidth().weight(1f, fill = false),
			shape = MaterialTheme.shapes.large,
			color = readability.background.takeOrElse { MaterialTheme.colorScheme.surfaceContainerHigh },
			contentColor = MaterialTheme.colorScheme.onSurface
		) {
			Text(
				text = segmentText,
				style = readability.textStyle,
				modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(24.dp)
			)
		}
		if (note != null) {
			Spacer(modifier = Modifier.height(16.dp))
			// TRANSLATORS: TalkBack label for the note shown under the passage being read; {} is the note's text
			val noteLabel = t("Note: {}", note)
			Surface(
				onClick = onEditNote,
				modifier = Modifier.fillMaxWidth().semantics { contentDescription = noteLabel },
				shape = MaterialTheme.shapes.medium,
				color = MaterialTheme.colorScheme.secondaryContainer,
				contentColor = MaterialTheme.colorScheme.onSecondaryContainer
			) {
				Text(note, Modifier.padding(12.dp), style = MaterialTheme.typography.bodyMedium, maxLines = 4)
			}
		}
		val shownPercent = chapterProgress?.percent ?: progressPercent
		val progressLines = if (chapterProgress != null) {
			listOf(chapterProgressText(chapterProgress))
		} else {
			listOfNotNull(
				// TRANSLATORS: How far through the document the reader has got, shown under the read-aloud progress bar; {} is a whole-number percentage
				progressPercent?.let { t("{}% through", it.toString()) },
				audioTime
			)
		}
		if (progressLines.isNotEmpty()) {
			Spacer(modifier = Modifier.height(16.dp))
			val toggleLabel = if (chapterProgress != null) {
				// TRANSLATORS: What tapping the chapter's progress under the read-aloud bar does: it switches to how far through the whole book the reader is
				t("Show book progress")
			} else {
				// TRANSLATORS: What tapping the book's progress under the read-aloud bar does: it switches to how far through the current chapter the reader is and how much of it is left
				t("Show chapter progress")
			}
			val tappable = if (canShowChapterProgress) {
				Modifier.clickable(onClickLabel = toggleLabel, role = Role.Button, onClick = onToggleChapterProgress)
			} else {
				Modifier
			}
			Column(
				modifier = Modifier.fillMaxWidth().then(tappable).padding(vertical = 8.dp),
				horizontalAlignment = Alignment.CenterHorizontally,
				verticalArrangement = Arrangement.spacedBy(8.dp)
			) {
				if (shownPercent != null) {
					// The text below says the same number, so the bar is for the eye only.
					LinearProgressIndicator(
						progress = { shownPercent / 100f },
						modifier = Modifier.fillMaxWidth().clearAndSetSemantics { }
					)
				}
				for (line in progressLines) {
					Text(
						line,
						style = MaterialTheme.typography.labelMedium,
						color = MaterialTheme.colorScheme.onSurfaceVariant,
						textAlign = TextAlign.Center
					)
				}
			}
		}
		if (sleepTimerRemaining == null) return@Column
		Spacer(modifier = Modifier.height(16.dp))
		val minutes = sleepTimerRemaining / 60
		val seconds = sleepTimerRemaining % 60
		Text(
			// TRANSLATORS: Countdown shown while the reading sleep timer is active; {} is the remaining time as minutes:seconds
			t("Sleep timer: {}", "%d:%02d".format(Locale.getDefault(), minutes, seconds)),
			style = MaterialTheme.typography.labelMedium,
			color = MaterialTheme.colorScheme.onSurfaceVariant,
			modifier = Modifier.semantics {
				customActions = listOf(
					// TRANSLATORS: Accessibility action to cancel the active reading sleep timer
					CustomAccessibilityAction(t("Cancel sleep timer")) {
						onCancelSleepTimer()
						true
					}
				)
			}
		)
	}
}
