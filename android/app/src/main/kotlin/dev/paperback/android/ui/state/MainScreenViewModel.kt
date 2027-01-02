package dev.paperback.android.ui.state

import android.app.Application
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Environment
import android.provider.OpenableColumns
import android.widget.Toast
import androidx.core.net.toUri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dev.paperback.android.Translations
import dev.paperback.android.assetLocaleTags
import dev.paperback.android.bestLocaleMatch
import dev.paperback.android.saveNow
import dev.paperback.android.saveSoon
import dev.paperback.android.t
import dev.paperback.android.tts.TtsManager
import dev.paperback.android.ui.dialogs.GO_TO_LINE
import dev.paperback.android.ui.dialogs.GO_TO_PAGE
import dev.paperback.android.ui.dialogs.GO_TO_PERCENTAGE
import dev.paperback.android.ui.screens.needsAllFilesAccessPermission
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.paperback.ConfigManagerFfi
import uniffi.paperback.DisplaySettings
import uniffi.paperback.DocumentSession
import uniffi.paperback.ExportFormat
import uniffi.paperback.HeadingTreeFfi
import uniffi.paperback.LinkListFfi
import uniffi.paperback.MathForm
import uniffi.paperback.PageLayout
import uniffi.paperback.TextEncodingFfi
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.util.Locale

private const val ACTIVE_DOCUMENT_KEY = "active_document"

// The session offers no length of its own, but a hundred percent in is the end of the text.
private const val END_PERCENT = 100

/** Named as on iOS, which bundles the same file. */
private const val SAMPLE_BOOK = "Alice's Adventures in Wonderland.epub"

/** What decides how a document's text comes out, so one read before any of it changed can be told apart. */
private data class ReadSettings(
	val layout: PageLayout,
	val encoding: String?,
	val display: DisplaySettings,
	val version: String?
)

private fun DocumentSession.textLength(): Long = positionFromPercent(END_PERCENT)

// Reading, search, bookmarks and links already live in their own classes; what is left is the open tabs, which this is the one owner of.
@Suppress("LargeClass")
class MainScreenViewModel(application: Application) : AndroidViewModel(application) {
	private val context get() = getApplication<Application>()

	// Initialized here, not in a coroutine: reads before `initialize` return defaults, and ReaderSettings is built later in this constructor.
	private val config = ConfigManagerFfi().apply {
		initialize(application.filesDir.absolutePath + "/config.toml")
	}
	val configManager: ConfigManagerFfi get() = config

	val ttsManager = TtsManager(application, config)

	private val documentCache = DocumentCache(application.cacheDir)
	private val settingsTransfer = SettingsTransfer(config, application.cacheDir)

	private val _uiState = MutableStateFlow<MainScreenUiState>(MainScreenUiState.Idle)
	val uiState: StateFlow<MainScreenUiState> = _uiState.asStateFlow()

	private val currentTabs = mutableListOf<DocumentTabState>()
	private var currentActiveIndex = -1
	private var recentDocumentsList = emptyList<RecentDocumentItem>()

	// Lets updateTtsMetadata tell a real tab switch from closing a background tab, which leaves the active one unchanged.
	private var lastMetadataDocumentUri: String? = null

	private fun emitTabsState() {
		_uiState.value = MainScreenUiState.Success(currentTabs.toList(), currentActiveIndex, recentDocumentsList)
	}

	private fun persistActiveDocument(docKey: String) {
		viewModelScope.launch(Dispatchers.IO) {
			config.setAppString(ACTIVE_DOCUMENT_KEY, docKey)
			config.saveSoon()
		}
	}

	private val _supportedMimeTypes = MutableStateFlow<Array<String>>(arrayOf("*/*"))
	val supportedMimeTypes: StateFlow<Array<String>> = _supportedMimeTypes.asStateFlow()

	val settings = ReaderSettings(config)

	val search = DocumentSearch()

	private val _accessibilityAnnouncement = MutableSharedFlow<String>(extraBufferCapacity = 1)
	val accessibilityAnnouncement: SharedFlow<String> = _accessibilityAnnouncement.asSharedFlow()

	val reading = ReadingController(
		application,
		config,
		ttsManager,
		settings,
		search,
		viewModelScope,
		activeTab = { uiState.value.activeTab },
		announcer = ::announceForAccessibility
	)

	val navigation = NavigationRouter()

	val bookmarks =
		Bookmarks(config, reading, activeTab = { uiState.value.activeTab }, announcer = ::announceForAccessibility)

	val versions = Versions(
		config,
		activeTab = { uiState.value.activeTab },
		update = ::updateTab,
		reread = { rereadTabs() },
		announcer = ::announceForAccessibility
	)

	val brailleExporter = BrailleExporter(
		config,
		viewModelScope,
		activeTab = { uiState.value.activeTab },
		show = { navigation.brailleExportRequest.request() },
		announcer = ::announceForAccessibility
	)

	fun openBookmarks() {
		if (uiState.value.activeTab == null) return
		navigation.bookmarksRequest.request()
	}

	/** Downloads go where file managers can reach them, falling back to private storage when shared storage is missing. */
	val links = LinkOpener(
		viewModelScope,
		folder = { context.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: File(context.filesDir, "downloads") },
		onSaved = { openDocument(Uri.fromFile(it)) }
	)

	val toc = TocState()

	fun prepareToc() {
		val tab = uiState.value.activeTab
		toc.pointAt(tab?.toc.orEmpty(), reading.ttsPosition.value)
	}

	private val _currentHeadings = MutableStateFlow<HeadingTreeFfi?>(null)
	val currentHeadings: StateFlow<HeadingTreeFfi?> = _currentHeadings.asStateFlow()

	private val _currentLinks = MutableStateFlow<LinkListFfi?>(null)
	val currentLinks: StateFlow<LinkListFfi?> = _currentLinks.asStateFlow()

	private val _passwordPromptUri = MutableStateFlow<Uri?>(null)
	val passwordPromptUri = _passwordPromptUri.asStateFlow()

	private val _importPromptPath = MutableStateFlow<String?>(null)
	val importPromptPath: StateFlow<String?> = _importPromptPath.asStateFlow()

	fun confirmImportSettings() {
		val path = _importPromptPath.value ?: return
		config.importDocumentSettings(path)
		bookmarks.refresh()
		val tab = uiState.value.activeTab
		if (tab != null) {
			val savedPosition = config.getDocumentPosition(tab.documentUri)
			reading.updateTtsPosition(savedPosition)
			reading.refreshSegmentPreview()
			versions.followImport()
		}
		_importPromptPath.value = null
	}

	fun cancelImportSettings() {
		_importPromptPath.value = null
	}

	init {
		viewModelScope.launch(Dispatchers.IO) {
			documentCache.purgeLegacy()
			withContext(Dispatchers.Main) {
				ttsManager.loadConfigAndInit()
			}
			_supportedMimeTypes.value = mimeTypesFor(config.getSupportedExtensions())
			val restorePrevious = settings.restorePreviousDocuments.state.value
			val openedUris = if (restorePrevious) config.getOpenedDocuments() else emptyList()
			val activeDocKey = config.getAppString(ACTIVE_DOCUMENT_KEY, "")
			if (openedUris.isNotEmpty()) {
				val restoredTabs = mutableListOf<DocumentTabState>()
				for (uriString in openedUris) {
					val tab = prepareDocumentTabIO(uriString.toUri(), isRestore = true)
					if (tab != null) {
						restoredTabs.add(tab)
					}
				}
				val initialRecents = getRecentDocumentsListIO()
				withContext(Dispatchers.Main) {
					// A VIEW intent can open its tab while this restore is still parsing, so don't duplicate it or pull the reader off it.
					val openedBeforeRestore = currentTabs.isNotEmpty()
					for (restored in restoredTabs) {
						if (currentTabs.none { it.docKey == restored.docKey }) {
							currentTabs.add(restored)
						}
					}
					recentDocumentsList = initialRecents
					if (currentTabs.isEmpty()) {
						currentActiveIndex = -1
					} else if (!openedBeforeRestore) {
						val matchingIndex = currentTabs.indexOfFirst { it.docKey == activeDocKey }
						currentActiveIndex = if (matchingIndex != -1) matchingIndex else 0
					}
					emitTabsState()
					currentTabs.getOrNull(currentActiveIndex)?.let {
						reading.setPosition(it.savedPosition)
						updateTtsMetadata()
						reading.refreshSegmentPreview()
					}
				}
			} else {
				val initialRecents = getRecentDocumentsListIO()
				withContext(Dispatchers.Main) {
					recentDocumentsList = initialRecents
					emitTabsState()
				}
			}
		}
	}

	private suspend fun updateRecentDocuments() {
		val updatedList = getRecentDocumentsListIO()
		withContext(Dispatchers.Main) {
			recentDocumentsList = updatedList
		}
	}

	private suspend fun getRecentDocumentsListIO(): List<RecentDocumentItem> = withContext(Dispatchers.IO) {
		val recents = config.getRecentDocuments()
		val opened = config.getOpenedDocuments().toSet()
		recents.map { uriString ->
			val uri = uriString.toUri()
			var displayName = uri.lastPathSegment ?: uriString
			var isMissing = false

			if (uri.scheme == "content") {
				try {
					context.contentResolver.query(uri, null, null, null, null)?.use { cursor ->
						if (cursor.moveToFirst()) {
							val nameIndex = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
							if (nameIndex != -1) displayName = cursor.getString(nameIndex)
						} else {
							isMissing = true
						}
					} ?: run { isMissing = true }
					if (!isMissing) {
						context.contentResolver.openAssetFileDescriptor(uri, "r")?.close()
					}
				} catch (_: Exception) {
					isMissing = true
				}
			} else {
				val file = File(uri.path ?: uriString)
				displayName = file.name
				isMissing = !file.exists()
			}
			RecentDocumentItem(uriString, displayName, opened.contains(uriString), isMissing)
		}
	}

	/** Open tabs are left alone: a document being read is not one the reader is finished with. */
	fun clearRecentDocuments() {
		viewModelScope.launch(Dispatchers.IO) {
			config.clearRecentDocuments()
			updateRecentDocuments()
			withContext(Dispatchers.Main) {
				emitTabsState()
			}
		}
	}

	/** An open tab of it is closed first, as on Windows, so it isn't left open or brought back at the next launch, and closing it can't write back what was just removed. */
	fun removeRecentDocument(uriString: String) {
		val index = currentTabs.indexOfFirst { it.documentUri == uriString }
		val wasActive = index == currentActiveIndex
		val closedTab = if (index != -1) removeTabAt(index) else null
		viewModelScope.launch(Dispatchers.IO) {
			if (closedTab != null) {
				forgetClosedTabIO(closedTab)
			}
			config.removeDocumentHistory(uriString)
			config.saveSoon()
			updateRecentDocuments()
			withContext(Dispatchers.Main) {
				if (closedTab != null) showTabAfterClose(wasActive) else emitTabsState()
			}
		}
	}

	fun locateRecentDocument(oldUriString: String, newUri: Uri) {
		val newUriString = newUri.toString()
		viewModelScope.launch(Dispatchers.IO) {
			try {
				context.contentResolver.takePersistableUriPermission(newUri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
			} catch (_: SecurityException) {
			}
			config.renameDocumentPath(oldUriString, newUriString)
			config.saveSoon()
			updateRecentDocuments()
			withContext(Dispatchers.Main) {
				emitTabsState()
			}
		}
	}

	fun openDocument(uri: Uri, track: Boolean = true) = openDocuments(listOf(uri), track)

	// One after another in a single job: a job per document would race to add their tabs and write the config.
	fun openDocuments(uris: List<Uri>, track: Boolean = true) {
		viewModelScope.launch(Dispatchers.IO) {
			for (uri in uris) {
				val uriString = uri.toString()
				try {
					context.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
				} catch (_: SecurityException) {
				}
				if (track) {
					config.addRecentDocument(uriString)
					config.addOpenedDocument(uriString)
					config.saveSoon()
				}
				loadDocument(uri)
			}
		}
	}

	fun closeTab(index: Int) {
		if (index in currentTabs.indices) {
			val wasActive = index == currentActiveIndex
			val closedTab = removeTabAt(index)
			viewModelScope.launch(Dispatchers.IO) {
				forgetClosedTabIO(closedTab)
				config.saveSoon()
				updateRecentDocuments()
				withContext(Dispatchers.Main) {
					showTabAfterClose(wasActive)
				}
			}
		}
	}

	// One job for every tab, as opening several does, so they don't race to write the config.
	fun closeAllTabs() {
		if (currentTabs.isEmpty()) return
		val closedTabs = currentTabs.toList()
		currentTabs.clear()
		currentActiveIndex = -1
		viewModelScope.launch(Dispatchers.IO) {
			closedTabs.forEach { forgetClosedTabIO(it) }
			config.saveSoon()
			updateRecentDocuments()
			withContext(Dispatchers.Main) {
				showTabAfterClose(wasActive = true)
			}
		}
	}

	private fun forgetClosedTabIO(closedTab: DocumentTabState) {
		config.removeOpenedDocument(closedTab.documentUri)
		config.setDocumentOpened(closedTab.documentUri, false)
		config.forgetDisplayMap(closedTab.documentUri)
		documentCache.directoryFor(closedTab.documentUri).deleteRecursively()
	}

	// A tab before the active one shifts it down, so the index follows it rather than landing on the next document.
	private fun removeTabAt(index: Int): DocumentTabState {
		val tab = currentTabs.removeAt(index)
		if (index < currentActiveIndex) currentActiveIndex--
		currentActiveIndex = if (currentTabs.isEmpty()) -1 else currentActiveIndex.coerceIn(0, currentTabs.size - 1)
		return tab
	}

	private fun showTabAfterClose(wasActive: Boolean) {
		// A tab's savedPosition is where it was opened, so moving the reader there would lose the active document's place.
		if (!wasActive) {
			emitTabsState()
			return
		}
		if (currentActiveIndex != -1) {
			persistActiveDocument(currentTabs[currentActiveIndex].docKey)
		}
		emitTabsState()
		if (currentActiveIndex != -1) {
			reading.setPosition(currentTabs[currentActiveIndex].savedPosition)
			updateTtsMetadata()
			reading.refreshSegmentPreview()
		} else {
			reading.setPosition(0)
			reading.clearSegment()
			updateTtsMetadata()
		}
	}

	fun setActiveTab(index: Int) {
		if (index in currentTabs.indices && index != currentActiveIndex) {
			currentActiveIndex = index
			persistActiveDocument(currentTabs[index].docKey)
			emitTabsState()
			reading.setPosition(currentTabs[index].savedPosition)
			updateTtsMetadata()
			reading.refreshSegmentPreview()
		}
	}

	override fun onCleared() {
		reading.shutdown()
		Thread {
			try {
				config.saveNow()
			} catch (_: Exception) {
			}
		}.start()
	}

	/** The local path the core reads and the name to show: a content URI is copied out first, since the core can only open files. Null when the provider gives no stream. */
	private fun localFileFor(uri: Uri, uriString: String): Pair<String, String>? {
		if (uri.scheme != "content") {
			val absolutePath = uri.path ?: uriString
			return absolutePath to File(absolutePath).name
		}
		val inputStream = context.contentResolver.openInputStream(uri) ?: return null
		var name = ""
		context.contentResolver.query(uri, null, null, null, null)?.use { cursor ->
			if (cursor.moveToFirst()) {
				val nameIndex = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
				if (nameIndex != -1) name = cursor.getString(nameIndex)
			}
		}
		val ext = name.substringAfterLast('.', "epub").lowercase()
		val tempDir = documentCache.directoryFor(uriString)
		tempDir.deleteRecursively()
		tempDir.mkdirs()
		val tempFile = File(tempDir, name.ifBlank { "document.$ext" })
		FileOutputStream(tempFile).use { inputStream.copyTo(it) }
		inputStream.close()
		return tempFile.absolutePath to name
	}

	private fun readSettingsFor(uri: String, version: String?) =
		ReadSettings(config.pageLayoutFor(uri), config.getDocumentEncoding(uri), config.displaySettings(), version)

	private fun openSession(path: String, password: String, with: ReadSettings, language: String?) =
		DocumentSession.newFfi(
			path,
			password,
			"",
			false,
			with.layout,
			with.encoding,
			with.display,
			language,
			with.version
		)

	// Opening reads a provider's stream, copies it and parses it in Rust, and whichever of them fails, the document just doesn't open.
	@Suppress("TooGenericExceptionCaught")
	private suspend fun prepareDocumentTabIO(
		uri: Uri,
		providedPassword: String? = null,
		isRestore: Boolean = false
	): DocumentTabState? = withContext(Dispatchers.IO) {
		try {
			val uriString = uri.toString()
			val (absolutePath, displayName) = localFileFor(uri, uriString) ?: return@withContext null
			config.associateUriWithLocalFile(uriString, absolutePath)
			if (!isRestore && File(sidecarPathFor(absolutePath)).exists()) {
				_importPromptPath.value = absolutePath
			}
			val docKey = config.getDocKey(uriString)
			val password = providedPassword ?: config.getDocumentPassword(uriString)
			val readSettings = readSettingsFor(uriString, config.chosenRendition(uriString))
			val session = openSession(absolutePath, password, readSettings, Locale.getDefault().toLanguageTag())
			// Before any position is read, since the config keeps them in the text as parsed, with any hidden images still in it.
			config.setDisplayMap(uriString, session)
			session.startPosition()?.let { config.seedDocumentPosition(uriString, it) }
			config.seedDocumentNotes(uriString, session)
			val savedPosition = config.getDocumentPosition(uriString)
			if (providedPassword != null) {
				config.setDocumentPassword(uriString, providedPassword)
				config.saveSoon()
			}
			val initialScrollIndex = if (savedPosition > 0L) {
				(session.lineFromPosition(savedPosition) - 1L).toInt().coerceAtLeast(0)
			} else {
				0
			}
			DocumentTabState(
				session = session,
				title = session.title().ifBlank { displayName },
				author = session.author(),
				fileName = displayName,
				lineCount = session.lineCount(),
				toc = session.getToc(),
				documentUri = uriString,
				docKey = docKey,
				initialScrollIndex = initialScrollIndex,
				savedPosition = savedPosition,
				hasAudio = session.hasAudioFfi(),
				isAudioOnly = session.isAudioOnlyFfi(),
				localPath = absolutePath,
				hasPageLayout = config.pageLayoutAppliesTo(absolutePath),
				ownPageLayout = config.getDocumentPageLayout(uriString),
				takesTextEncoding = session.takesTextEncoding(),
				ownEncoding = readSettings.encoding,
				versions = session.renditionsFfi(),
				version = session.renditionFfi(),
				passedOverVersions = config.passedOverRenditions(uriString)
			)
		} catch (e: Exception) {
			val msg = e.message.orEmpty()
			if (msg.contains("[password_required]")) {
				withContext(Dispatchers.Main) {
					_passwordPromptUri.value = uri
				}
				return@withContext null
			}
			null
		}
	}

	private suspend fun loadDocument(uri: Uri, password: String? = null) = withContext(Dispatchers.IO) {
		if (currentTabs.isEmpty()) {
			_uiState.value = MainScreenUiState.Loading
		}
		val tabState = prepareDocumentTabIO(uri, password)
		if (tabState == null) {
			withContext(Dispatchers.Main) {
				if (password != null) {
					_uiState.value = MainScreenUiState.Error("Failed to open file or incorrect password")
				} else if (uri.scheme == "file" && needsAllFilesAccessPermission()) {
					navigation.permissionRationaleDialog.open()
				} else {
					_uiState.value = MainScreenUiState.Error("Failed to open file")
				}
				if (currentTabs.isNotEmpty()) {
					emitTabsState()
				}
			}
			return@withContext
		}
		val recentDocsUpdated = getRecentDocumentsListIO()
		withContext(Dispatchers.Main) {
			recentDocumentsList = recentDocsUpdated
			val existingIndex = currentTabs.indexOfFirst { it.docKey == tabState.docKey }
			if (existingIndex != -1) {
				val oldTab = currentTabs[existingIndex]
				if (oldTab.documentUri != uri.toString()) {
					viewModelScope.launch(Dispatchers.IO) {
						config.removeOpenedDocument(oldTab.documentUri)
						config.addOpenedDocument(uri.toString())
						config.saveSoon()
					}
					currentTabs[existingIndex] = tabState
				}
				currentActiveIndex = existingIndex
			} else {
				currentTabs.add(tabState)
				currentActiveIndex = currentTabs.size - 1
			}
			persistActiveDocument(tabState.docKey)
			emitTabsState()
			reading.setPosition(tabState.savedPosition)
			updateTtsMetadata()
			reading.refreshSegmentPreview()
		}
	}

	fun setPageLayout(layout: PageLayout) {
		if (layout == settings.pageLayout.state.value) return
		settings.pageLayout.set(layout)
		rereadTabs(currentTabs.filter { it.hasPageLayout && it.ownPageLayout == null })
	}

	fun setHideImages(hide: Boolean) {
		if (hide == settings.hideImages.state.value) return
		settings.hideImages.set(hide)
		rereadTabs(currentTabs.toList())
	}

	fun setRemoveBlankLines(remove: Boolean) {
		if (remove == settings.removeBlankLines.state.value) return
		settings.removeBlankLines.set(remove)
		rereadTabs(currentTabs.toList())
	}

	fun setMathForm(form: MathForm) {
		if (form == settings.mathForm.state.value) return
		settings.mathForm.set(form)
		rereadTabs(currentTabs.toList())
	}

	private var language = Translations.language

	/** The books outlive the activity Android restarts for a new language, and formulas shown in words follow the app's. */
	fun followLanguage() {
		if (language == Translations.language) return
		language = Translations.language
		if (settings.mathForm.state.value == MathForm.WORDS) rereadTabs(currentTabs.toList())
	}

	fun setDocumentPageLayout(layout: PageLayout?) {
		val tab = currentTabs.getOrNull(currentActiveIndex) ?: return
		if (!tab.hasPageLayout) return
		val before = config.pageLayoutFor(tab.documentUri)
		config.setDocumentPageLayout(tab.documentUri, layout)
		config.saveSoon()
		val updated = tab.copy(ownPageLayout = layout)
		currentTabs[currentActiveIndex] = updated
		emitTabsState()
		if (config.pageLayoutFor(tab.documentUri) != before) rereadTabs(listOf(updated))
	}

	/** Asked for each time, as the labels follow the app's language. */
	val textEncodings: List<TextEncodingFfi> get() = config.textEncodings()

	fun setDocumentEncoding(encoding: String?) {
		val tab = currentTabs.getOrNull(currentActiveIndex) ?: return
		if (!tab.takesTextEncoding || encoding == tab.ownEncoding) return
		config.setDocumentEncoding(tab.documentUri, encoding)
		config.saveSoon()
		val updated = tab.copy(ownEncoding = encoding)
		currentTabs[currentActiveIndex] = updated
		emitTabsState()
		rereadTabs(listOf(updated))
	}

	/** The tabs a changed setting has read again, by docKey, until their turn comes. */
	private val tabsDue = mutableSetOf<String>()

	private var rereadJob: Job? = null

	/**
	 * Reads [tabs] again, and any tab that wants another version, from the copies already parsed, so each stays where it is and keeps its reader's place.
	 * Each pass waits for the one before, so of several versions asked for quickly only the last is read.
	 */
	private fun rereadTabs(tabs: List<DocumentTabState> = emptyList()) {
		tabsDue += tabs.map { it.docKey }
		val previous = rereadJob
		rereadJob = viewModelScope.launch {
			previous?.join()
			val due = tabsDue.toSet()
			tabsDue.clear()
			for (tab in currentTabs.filter { it.docKey in due || it.wantedVersion != null }) {
				reread(tab.docKey, isDue = tab.docKey in due)
			}
		}
	}

	private suspend fun reread(docKey: String, isDue: Boolean) {
		// Looked up again, since reading the tab before this one took a while.
		val tab = currentTabs.firstOrNull { it.docKey == docKey } ?: return
		if (!isDue && tab.wantedVersion == null) return
		val uri = tab.documentUri
		val readSettings = readSettingsFor(uri, tab.wantedVersion ?: tab.version?.path)
		val password = config.getDocumentPassword(uri)
		// The one it was opened in, so a book in several stays in the same one.
		val language = tab.session.language()
		val session = withContext(Dispatchers.IO) {
			try {
				openSession(tab.localPath, password, readSettings, language)
			} catch (_: Exception) {
				null
			}
		}
		// A note is for a position in the text as it was.
		bookmarks.noteTarget.first { it == null }
		// Closed meanwhile.
		val current = currentTabs.firstOrNull { it.docKey == docKey } ?: return
		if (isStale(current, readSettings)) {
			// A version asked for meanwhile has a pass of its own coming, but a setting's pass may have been this one.
			if (isDue) rereadTabs(listOf(current))
			return
		}
		val wanted = current.wantedVersion
		if (wanted != null && wanted == readSettings.version && session?.renditionFfi()?.path != wanted) {
			versions.giveUp(docKey, wanted)
			if (isDue) rereadTabs(listOf(current))
		} else if (session != null) {
			replaceSession(current, session)
		}
	}

	private fun isStale(tab: DocumentTabState, read: ReadSettings): Boolean {
		val now = readSettingsFor(tab.documentUri, read.version)
		// A layout changed in Settings says nothing about a document without pages.
		return now.copy(layout = if (tab.hasPageLayout) now.layout else read.layout) != read ||
			(read.version != tab.wantedVersion && read.version != tab.version?.path)
	}

	private fun replaceSession(old: DocumentTabState, session: DocumentSession) {
		val uri = old.documentUri
		val index = currentTabs.indexOfFirst { it.docKey == old.docKey }
		val isActive = index == currentActiveIndex
		val wasPlaying = isActive && reading.isPlaying()
		val oldPosition = if (isActive) reading.ttsPosition.value else config.getDocumentPosition(uri)
		// Through the old session's map, since the new one takes the place saved along.
		config.setDocumentPosition(uri, oldPosition)
		val position = session.placeFrom(old.session, oldPosition)
			?: positionAfterReread(oldPosition, old.session.textLength(), session.textLength())
		val version = session.renditionFfi()
		// Before the position is saved, so it's saved through the new session's map.
		config.setDisplayMap(uri, session)
		config.setDocumentPosition(uri, position)
		val isWanted = version != null && version.path == old.wantedVersion
		if (isWanted) config.chooseRendition(uri, version.path)
		config.saveSoon()
		val tab = old.copy(
			session = session,
			title = session.title().ifBlank { old.fileName },
			author = session.author(),
			lineCount = session.lineCount(),
			toc = session.getToc(),
			initialScrollIndex = lineIndexFor(session.lineFromPosition(position)),
			savedPosition = position,
			hasAudio = session.hasAudioFfi(),
			isAudioOnly = session.isAudioOnlyFfi(),
			versions = session.renditionsFfi(),
			version = version,
			wantedVersion = old.wantedVersion.takeUnless { isWanted },
			unreadableVersions = if (isWanted) old.unreadableVersions - version.path else old.unreadableVersions
		)
		currentTabs[index] = tab
		emitTabsState()
		if (!isActive) return
		if (version?.path != old.version?.path) {
			reading.changeVersion(tab, wasPlaying)
			// TalkBack would talk over the book being read aloud.
			if (!wasPlaying) versions.landOn(position)
		} else {
			reading.updateTtsPosition(position)
		}
		bookmarks.refresh()
	}

	private fun updateTab(docKey: String, change: (DocumentTabState) -> DocumentTabState) {
		val index = currentTabs.indexOfFirst { it.docKey == docKey }
		if (index == -1) return
		currentTabs[index] = change(currentTabs[index])
		emitTabsState()
	}

	fun openVersions() {
		// The menu hides the entry, but Ctrl+F8 would otherwise open an empty list.
		if (versions.isOnlyOne()) return
		navigation.versionsRequest.request()
	}

	fun exportCurrentSettings(): Boolean {
		val tab = uiState.value.activeTab ?: return false
		return settingsTransfer.exportToSidecar(tab.documentUri)
	}

	fun exportSettingsToUri(context: Context, destUri: Uri): Boolean {
		val tab = uiState.value.activeTab ?: return false
		return settingsTransfer.exportTo(context, tab.documentUri, destUri)
	}

	fun exportDocumentToUri(context: Context, destUri: Uri, format: ExportFormat): Boolean {
		val tab = uiState.value.activeTab ?: return false
		return try {
			val content = tab.session.renderExportFfi(format)
			context.contentResolver.openOutputStream(destUri)?.use { out ->
				out.write(content.toByteArray(Charsets.UTF_8))
			}
			true
		} catch (_: Exception) {
			false
		}
	}

	fun importSettingsFromUri(context: Context, sourceUri: Uri): Boolean {
		val tab = uiState.value.activeTab ?: return false
		if (!settingsTransfer.importFrom(context, tab.documentUri, sourceUri)) return false
		bookmarks.refresh()
		val savedPosition = config.getDocumentPosition(tab.documentUri)
		if (savedPosition > 0L) {
			reading.updateTtsPosition(savedPosition)
		}
		// Called off the main thread, which the tabs belong to.
		viewModelScope.launch { versions.followImport() }
		return true
	}

	private fun updateTtsMetadata() {
		// A search belongs to its document, but closing a background tab also lands here and must not wipe the active tab's search.
		val activeDocumentUri = currentTabs.getOrNull(currentActiveIndex)?.documentUri
		if (activeDocumentUri != lastMetadataDocumentUri) {
			lastMetadataDocumentUri = activeDocumentUri
			search.clear()
		}
		reading.follow(currentTabs.getOrNull(currentActiveIndex))
	}

	fun openExportDocumentDialog() {
		// The menu hides the entry, but Ctrl+E would otherwise arm a dialog that appears over the next document opened.
		if (uiState.value.activeTab == null) return
		navigation.exportDocumentDialog.open()
	}

	fun openWordCountDialog() {
		// The menu hides the entry, but Ctrl+W would otherwise open a dialog full of zeroes.
		if (uiState.value.activeTab?.isAudioOnly == true) return
		navigation.wordCountDialog.open()
	}

	fun openElements() {
		val tab = uiState.value.activeTab ?: return
		// The menu hides the entry, but F7 would otherwise open two empty lists for an audio-only book.
		if (tab.isAudioOnly) return
		viewModelScope.launch(Dispatchers.IO) {
			val pos = reading.ttsPosition.value
			val headings = tab.session.getHeadingTreeFfi(pos)
			val links = tab.session.getLinkListFfi(pos)
			withContext(Dispatchers.Main) {
				_currentHeadings.value = headings
				_currentLinks.value = links
				// Only once the lists are in hand, so the screen never appears empty and then fills in.
				navigation.elementsRequest.request()
			}
		}
	}

	fun clearElements() {
		_currentHeadings.value = null
		_currentLinks.value = null
	}

	fun announceForAccessibility(message: String) {
		_accessibilityAnnouncement.tryEmit(message)
	}

	fun openGoToDialog(initialMode: String = GO_TO_LINE) {
		val tab = uiState.value.activeTab
		var mode = initialMode
		// Line and page mean nothing when the text is one blank line per audio file.
		if (tab != null && tab.isAudioOnly) {
			mode = GO_TO_PERCENTAGE
		} else if (tab != null && mode == GO_TO_PAGE && tab.session.pageCountFfi() == 0) {
			// TRANSLATORS: Announced when the Go To Page shortcut is used on a document with no page numbers
			announceForAccessibility(t("This document does not contain pages."))
			return
		}
		navigation.openGoTo(mode)
	}

	fun submitPassword(password: String) {
		val uri = _passwordPromptUri.value ?: return
		_passwordPromptUri.value = null
		viewModelScope.launch { loadDocument(uri, password) }
	}

	fun cancelPasswordPrompt() {
		val uriStr = _passwordPromptUri.value?.toString()
		_passwordPromptUri.value = null
		viewModelScope.launch(Dispatchers.IO) {
			if (uriStr != null) {
				config.removeOpenedDocument(uriStr)
				config.setDocumentOpened(uriStr, false)
				config.saveSoon()
				updateRecentDocuments()
			}
			withContext(Dispatchers.Main) {
				emitTabsState()
			}
		}
	}

	/** The illustrated Alice that comes with the app, copied out once so it is the reader's own book, which keeps its place and recent-documents entry across updates. */
	fun openSampleBook() {
		viewModelScope.launch(Dispatchers.IO) {
			val copy = File(context.filesDir, SAMPLE_BOOK)
			try {
				if (!copy.exists()) {
					val partial = File(context.filesDir, "$SAMPLE_BOOK.part")
					context.assets.open(SAMPLE_BOOK).use { input -> FileOutputStream(partial).use { input.copyTo(it) } }
					partial.renameTo(copy)
				}
				withContext(Dispatchers.Main) { openDocument(Uri.fromFile(copy)) }
			} catch (_: IOException) {
				withContext(Dispatchers.Main) {
					Toast.makeText(context, t("Failed to load document."), Toast.LENGTH_LONG).show()
				}
			}
		}
	}

	fun openHelpDocument() {
		// Readmes are named for the po files (readme-zh_CN.html), so asking for the bare device language (readme-zh.html) only ever found English.
		val lang = bestLocaleMatch(assetLocaleTags(context, "readmes", "readme-", ".html"), Locale.getDefault())
		viewModelScope.launch(Dispatchers.IO) {
			try {
				val assetStream = try {
					context.assets.open("readmes/readme-$lang.html")
				} catch (_: IOException) {
					context.assets.open("readmes/readme.html")
				}
				val tempFile = File(context.cacheDir, "readme-$lang.html")
				assetStream.use { input ->
					FileOutputStream(tempFile).use { output ->
						input.copyTo(output)
					}
				}
				withContext(Dispatchers.Main) {
					openDocument(Uri.fromFile(tempFile), track = false)
				}
			} catch (_: Exception) {
				withContext(Dispatchers.Main) {
					// TRANSLATORS: Toast shown when the bundled Help document fails to load
					Toast.makeText(context, t("Failed to load document."), Toast.LENGTH_LONG).show()
				}
			}
		}
	}
}
