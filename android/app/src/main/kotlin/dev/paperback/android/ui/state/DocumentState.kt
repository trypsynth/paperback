package dev.paperback.android.ui.state

import uniffi.paperback.DocumentSession
import uniffi.paperback.PageLayout
import uniffi.paperback.Rendition
import uniffi.paperback.TocEntry

data class DocumentTabState(
	val session: DocumentSession,
	val title: String,
	val author: String,
	val fileName: String,
	val lineCount: Long,
	val toc: List<TocEntry>,
	val documentUri: String,
	val docKey: String,
	val initialScrollIndex: Int = 0,
	val savedPosition: Long = 0L,
	val hasAudio: Boolean = false,
	/** The text spine only anchors the audio, e.g. a zip of narration files. */
	val isAudioOnly: Boolean = false,
	/** The copy that is parsed, which a content URI's document is read from again when its page layout or encoding changes. */
	val localPath: String = "",
	val hasPageLayout: Boolean = false,
	/** Null follows the app's page layout. */
	val ownPageLayout: PageLayout? = null,
	val takesTextEncoding: Boolean = false,
	/** The name of the encoding chosen for it; null detects it. */
	val ownEncoding: String? = null,
	/** Empty for a book with only one. */
	val versions: List<Rendition> = emptyList(),
	/** The one being read; null when the book has only one. */
	val version: Rendition? = null,
	/** The path of the version asked for, until it has been read. */
	val wantedVersion: String? = null,
	/** The paths of those stepping leaves out because the reader turned them off in this book. */
	val passedOverVersions: List<String> = emptyList(),
	/** The paths of those that turned out not to be readable, which stepping leaves out too. */
	val unreadableVersions: List<String> = emptyList()
) {
	/** The version asked for, while it is still being read, or else the one being read. */
	val currentVersion: Rendition? get() = versions.firstOrNull { it.path == wantedVersion } ?: version
}

data class RecentDocumentItem(
	val uri: String,
	val displayName: String,
	val isOpen: Boolean,
	val isMissing: Boolean = false
)

sealed interface MainScreenUiState {
	object Idle : MainScreenUiState

	object Loading : MainScreenUiState

	data class Success(
		val tabs: List<DocumentTabState>,
		val activeTabIndex: Int,
		val recentDocuments: List<RecentDocumentItem> = emptyList()
	) : MainScreenUiState {
		val activeTab: DocumentTabState? get() = tabs.getOrNull(activeTabIndex)
	}

	data class Error(val message: String) : MainScreenUiState
}

val MainScreenUiState.activeTab: DocumentTabState?
	get() = (this as? MainScreenUiState.Success)?.activeTab

/** A position before the first line reports line zero, which would otherwise index off the front of the list. */
fun lineIndexFor(line: Long): Int = (line - 1).toInt().coerceAtLeast(0)

/** Offsets shift when a document is read again with another layout, so the place is carried over as the same share of the text. */
fun positionAfterReread(position: Long, oldLength: Long, newLength: Long): Long {
	if (oldLength <= 0L) return 0L
	return (position.toDouble() * newLength / oldLength).toLong().coerceIn(0L, newLength.coerceAtLeast(0L))
}
