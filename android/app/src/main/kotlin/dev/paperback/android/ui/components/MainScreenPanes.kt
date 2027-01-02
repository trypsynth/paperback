package dev.paperback.android.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.MenuBook
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.takeOrElse
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.paperback.android.t
import dev.paperback.android.ui.state.RecentDocumentItem
import dev.paperback.android.ui.state.chapterProgressText
import dev.paperback.android.ui.state.formatCountdown
import uniffi.paperback.ChapterProgressFfi
import kotlin.math.roundToInt
import kotlin.math.sign
import androidx.compose.foundation.lazy.items as lazyItems

private const val RECENT_DOCUMENTS_PREVIEW_COUNT = 5

/** A first-time reader has no book on hand yet, so this says what Paperback does and offers one to try, above the books read lately. */
@Composable
fun NoDocumentPane(
	recentDocuments: List<RecentDocumentItem>,
	onOpenBook: () -> Unit,
	onTrySampleBook: () -> Unit,
	onOpenDocument: (String) -> Unit,
	onRemoveDocument: (String) -> Unit,
	onLocateDocument: (String) -> Unit,
	onShowAllDocuments: () -> Unit
) {
	LazyColumn(
		modifier = Modifier.fillMaxSize(),
		contentPadding = PaddingValues(vertical = 16.dp),
		horizontalAlignment = Alignment.CenterHorizontally
	) {
		item { Welcome(onOpenBook, onTrySampleBook) }
		if (recentDocuments.isNotEmpty()) {
			item {
				HorizontalDivider(modifier = Modifier.padding(top = 24.dp))
				Text(
					// TRANSLATORS: Heading above the list of recently opened documents, shown when no document is currently open
					t("Recent Documents"),
					style = MaterialTheme.typography.titleMedium,
					modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp).semantics { heading() }
				)
			}
			lazyItems(recentDocuments.take(RECENT_DOCUMENTS_PREVIEW_COUNT)) { recentDoc ->
				Box(modifier = Modifier.padding(horizontal = 16.dp)) {
					RecentDocumentItemRow(
						item = recentDoc,
						showClosedStatus = false,
						onOpen = { onOpenDocument(recentDoc.uri) },
						onRemove = { onRemoveDocument(recentDoc.uri) },
						onLocate = { onLocateDocument(recentDoc.uri) }
					)
				}
			}
			item {
				TextButton(onClick = onShowAllDocuments, modifier = Modifier.padding(top = 8.dp)) {
					// TRANSLATORS: Button below the short recent-documents preview that opens the full Recent Documents screen
					Text(t("Show All"))
				}
			}
		}
	}
}

@Composable
private fun Welcome(onOpenBook: () -> Unit, onTrySampleBook: () -> Unit) {
	Column(
		modifier = Modifier.widthIn(max = 520.dp).padding(horizontal = 32.dp, vertical = 16.dp),
		horizontalAlignment = Alignment.CenterHorizontally,
		verticalArrangement = Arrangement.spacedBy(16.dp)
	) {
		Icon(
			Icons.AutoMirrored.Filled.MenuBook,
			contentDescription = null,
			tint = MaterialTheme.colorScheme.primary,
			modifier = Modifier.size(56.dp)
		)
		Text(
			// TRANSLATORS: Heading in the main reading area when no document is open
			t("Read or listen to any book"),
			style = MaterialTheme.typography.headlineSmall,
			textAlign = TextAlign.Center,
			modifier = Modifier.semantics { heading() }
		)
		Text(
			// TRANSLATORS: Under the heading shown on Android when no document is open, saying where books come from
			t("Open EPUB, PDF, Word and many more formats from your phone, Google Drive, or any app that shares them."),
			style = MaterialTheme.typography.bodyMedium,
			color = MaterialTheme.colorScheme.onSurfaceVariant,
			textAlign = TextAlign.Center
		)
		Column(modifier = Modifier.widthIn(max = 320.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
			Button(onClick = onOpenBook, modifier = Modifier.fillMaxWidth()) {
				// TRANSLATORS: Main button shown when no document is open, choosing a book to open
				Text(t("Open a Book"))
			}
			OutlinedButton(onClick = onTrySampleBook, modifier = Modifier.fillMaxWidth()) {
				// TRANSLATORS: Button shown when no document is open, opening the illustrated Alice's Adventures in Wonderland that comes with the app
				Text(t("Try a Sample Book"))
			}
			// Android has no hints, so what the sample is shows under its button, for everyone.
			Text(
				// TRANSLATORS: Shown under the Try a Sample Book button, saying which book it opens
				t("Opens Alice's Adventures in Wonderland, with its illustrations."),
				style = MaterialTheme.typography.bodySmall,
				color = MaterialTheme.colorScheme.onSurfaceVariant,
				textAlign = TextAlign.Center,
				modifier = Modifier.fillMaxWidth()
			)
		}
	}
}

/** One passage has the screen to itself, so it is larger than in Read. */
private const val PASSAGE_EMPHASIS = 1.3f

/** The card is a shade off the page, so it stands out on paper as Material's container stands out on the theme's surface. */
private const val PASSAGE_CARD_SHADE = 0.05f

private val PERCENT_RANGE = 0f..100f

/** One step per whole percent, so TalkBack's swipe-to-adjust moves by one rather than jumping. */
private const val PERCENT_ACCESSIBILITY_STEPS = 99

private const val MAX_PASSAGE_WIDTH = 680

@Composable
fun ReadAloudPane(
	chapterTitle: String?,
	segmentText: String,
	readability: ReadabilityStyle,
	progressPercent: Int?,
	audioTime: String?,
	onSeekPercent: (Int) -> Unit,
	onStepPercent: (Int) -> Unit,
	note: String? = null,
	onEditNote: () -> Unit = {},
	// Null for a book with only one.
	version: String? = null,
	onStepVersion: (forward: Boolean) -> Unit = {},
	onOpenVersions: () -> Unit = {},
	chapterProgress: ChapterProgressFfi?,
	canShowChapterProgress: Boolean,
	onToggleChapterProgress: () -> Unit,
	sleepTimerRemaining: Int?,
	onCancelSleepTimer: () -> Unit
) {
	val page = readability.background
	Column(
		modifier = Modifier
			.fillMaxSize()
			.then(if (page.isSpecified) Modifier.background(page) else Modifier)
			.padding(horizontal = 20.dp, vertical = 12.dp),
		horizontalAlignment = Alignment.CenterHorizontally,
		verticalArrangement = Arrangement.spacedBy(16.dp)
	) {
		if (chapterTitle != null) {
			Text(
				chapterTitle,
				style = MaterialTheme.typography.titleSmall,
				color = MaterialTheme.colorScheme.onSurfaceVariant,
				maxLines = 1,
				overflow = TextOverflow.Ellipsis,
				modifier = Modifier.semantics { heading() }
			)
		}
		Spacer(modifier = Modifier.weight(1f, fill = false))
		PassageCard(segmentText, readability, modifier = Modifier.weight(1f, fill = false))
		Spacer(modifier = Modifier.weight(1f, fill = false))
		if (note != null) {
			// TRANSLATORS: TalkBack label for the note shown under the passage being read; {} is the note's text
			val noteLabel = t("Note: {}", note)
			Surface(
				onClick = onEditNote,
				modifier = Modifier.fillMaxWidth().widthIn(max = MAX_PASSAGE_WIDTH.dp).semantics { contentDescription = noteLabel },
				shape = MaterialTheme.shapes.medium,
				color = MaterialTheme.colorScheme.secondaryContainer,
				contentColor = MaterialTheme.colorScheme.onSecondaryContainer
			) {
				Text(note, Modifier.padding(12.dp), style = MaterialTheme.typography.bodyMedium, maxLines = 4)
			}
		}
		if (version != null) VersionControl(version, onStepVersion, onOpenVersions)
		if (progressPercent != null) {
			BookProgressSlider(progressPercent, audioTime, onSeekPercent, onStepPercent)
		} else if (audioTime != null) {
			Text(
				audioTime,
				style = MaterialTheme.typography.labelMedium,
				color = MaterialTheme.colorScheme.onSurfaceVariant
			)
		}
		if (canShowChapterProgress) {
			ChapterProgressToggle(chapterProgress, onToggleChapterProgress)
		}
		if (sleepTimerRemaining != null) {
			Text(
				// TRANSLATORS: Countdown shown while the reading sleep timer is active; {} is the remaining time as minutes:seconds
				t("Sleep timer: {}", formatCountdown(sleepTimerRemaining)),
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
}

/** As tall as the passage needs, scrolling once it is taller than the room there is. */
@Composable
private fun PassageCard(segmentText: String, readability: ReadabilityStyle, modifier: Modifier) {
	val page = readability.background
	val base = readability.textStyle
	val style = base.copy(fontSize = base.fontSize * PASSAGE_EMPHASIS, lineHeight = base.lineHeight * PASSAGE_EMPHASIS)
	val themeCard = MaterialTheme.colorScheme.surfaceContainerHigh
	val cardColor = if (page.isSpecified) lerp(page, style.color, PASSAGE_CARD_SHADE) else themeCard
	Surface(
		modifier = modifier.fillMaxWidth().widthIn(max = MAX_PASSAGE_WIDTH.dp),
		shape = MaterialTheme.shapes.extraLarge,
		color = cardColor,
		contentColor = style.color.takeOrElse { MaterialTheme.colorScheme.onSurface }
	) {
		val scroll = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(20.dp)
		if (segmentText.isEmpty()) {
			Text(
				// TRANSLATORS: Placeholder shown in the read-aloud view before the user has started playback
				t("Press play to start listening."),
				style = MaterialTheme.typography.bodyLarge,
				color = MaterialTheme.colorScheme.onSurfaceVariant,
				textAlign = TextAlign.Center,
				modifier = scroll
			)
		} else {
			Text(segmentText, style = style, modifier = scroll)
		}
	}
}

/** How far through the book, which a drag or a TalkBack swipe moves: a swipe goes a percent at a time, and a drag lands when the finger lifts so the book isn't sought on every step of it. */
@Composable
private fun BookProgressSlider(
	percent: Int,
	audioTime: String?,
	onSeekPercent: (Int) -> Unit,
	onStepPercent: (Int) -> Unit
) {
	var dragging by remember { mutableStateOf<Float?>(null) }
	val shown = dragging?.roundToInt() ?: percent
	val value = listOfNotNull("$shown%", audioTime)
	// TRANSLATORS: TalkBack label for the Listen screen's slider showing, and moving, how far through the book the reader is
	val label = t("Book progress")
	Column(
		modifier = Modifier.fillMaxWidth().widthIn(max = MAX_PASSAGE_WIDTH.dp).clearAndSetSemantics {
			contentDescription = label
			stateDescription = value.joinToString(", ")
			progressBarRangeInfo = ProgressBarRangeInfo(shown.toFloat(), PERCENT_RANGE, PERCENT_ACCESSIBILITY_STEPS)
			setProgress { target ->
				val delta = target.roundToInt() - percent
				if (delta != 0) onStepPercent(delta.sign)
				true
			}
		},
		horizontalAlignment = Alignment.CenterHorizontally
	) {
		// Deprecated in Compose 1.13, kept like Settings' sliders: its replacement changes what TalkBack reads, and the semantics above speak for it anyway.
		@Suppress("DEPRECATION")
		Slider(
			value = dragging ?: percent.toFloat(),
			onValueChange = { dragging = it },
			onValueChangeFinished = {
				dragging?.let { onSeekPercent(it.roundToInt()) }
				dragging = null
			},
			valueRange = PERCENT_RANGE,
			steps = 0
		)
		Text(
			value.joinToString(" · "),
			style = MaterialTheme.typography.labelMedium,
			color = MaterialTheme.colorScheme.onSurfaceVariant
		)
	}
}

/** The chapter's place and what is left of it, swapped in for the book's on a tap. */
@Composable
private fun ChapterProgressToggle(chapterProgress: ChapterProgressFfi?, onToggle: () -> Unit) {
	val toggleLabel = if (chapterProgress != null) {
		// TRANSLATORS: What tapping the chapter's progress under the read-aloud bar does: it switches to how far through the whole book the reader is
		t("Show book progress")
	} else {
		// TRANSLATORS: What tapping the book's progress under the read-aloud bar does: it switches to how far through the current chapter the reader is and how much of it is left
		t("Show chapter progress")
	}
	if (chapterProgress == null) {
		TextButton(onClick = onToggle) { Text(toggleLabel) }
		return
	}
	Text(
		chapterProgressText(chapterProgress),
		style = MaterialTheme.typography.labelMedium,
		color = MaterialTheme.colorScheme.onSurfaceVariant,
		textAlign = TextAlign.Center,
		modifier = Modifier.clickable(onClickLabel = toggleLabel, role = Role.Button, onClick = onToggle).padding(8.dp)
	)
}
