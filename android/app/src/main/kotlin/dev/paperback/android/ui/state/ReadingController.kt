package dev.paperback.android.ui.state

import android.app.Application
import dev.paperback.android.saveSoon
import dev.paperback.android.t
import dev.paperback.android.tts.Narrator
import dev.paperback.android.tts.RecordedNarration
import dev.paperback.android.tts.RecordedNarrator
import dev.paperback.android.tts.SpokenNarrator
import dev.paperback.android.tts.TtsManager
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.paperback.ChapterProgressFfi
import uniffi.paperback.ConfigManagerFfi
import uniffi.paperback.DocumentSession
import uniffi.paperback.ReadingStepFfi
import uniffi.paperback.SegmentDirectionFfi
import uniffi.paperback.SegmentTypeFfi
import uniffi.paperback.StepUnitFfi

private const val AUDIO_SEEK_AMOUNT_KEY = "audio_seek_amount_seconds"
private const val DEFAULT_AUDIO_SEEK_SECONDS = 10

// Each is a piece of MainScreenViewModel that reading drives or reports to; bundling them into one object would only move the list.
@Suppress("LongParameterList")
class ReadingController(
	application: Application,
	private val config: ConfigManagerFfi,
	private val ttsManager: TtsManager,
	private val settings: ReaderSettings,
	private val search: DocumentSearch,
	private val scope: CoroutineScope,
	private val activeTab: () -> DocumentTabState?,
	private val announcer: (String) -> Unit
) {
	private val narration = RecordedNarration(application, config, scope)

	private val recordedNarrator = RecordedNarrator(narration)

	val audioSpeed: StateFlow<Float> get() = narration.speed

	fun setAudioSpeed(speed: Float) = narration.setSpeed(speed)

	private val spokenNarrator = SpokenNarrator(ttsManager) { speakCurrentSegment() }

	/** Worked out per call rather than held, so switching tabs needs no bookkeeping. */
	private val narrator: Narrator
		get() = if (activeTab()?.hasAudio == true) recordedNarrator else spokenNarrator

	private val _currentNavUnit = MutableStateFlow<NavUnit>(NavUnit.Segment(SegmentTypeFfi.PARAGRAPH))
	val currentNavUnit: StateFlow<NavUnit> = _currentNavUnit.asStateFlow()

	// So a seek that stays in the same file doesn't repeat its name every time.
	private var lastAnnouncedAudioSource: Int? = null

	private val _ttsPosition = MutableStateFlow(0L)
	val ttsPosition: StateFlow<Long> = _ttsPosition.asStateFlow()

	private val _currentSegmentText = MutableStateFlow("")
	val currentSegmentText: StateFlow<String> = _currentSegmentText.asStateFlow()

	val sleepTimer = SleepTimer(scope) { pauseTts() }

	/** Steps by bookmark when Bookmark is the unit: forward, speak, announce. Set by [Bookmarks], which owns the stepping. */
	internal var stepBookmark: ((Boolean, Boolean, Boolean) -> Unit)? = null

	fun isPlaying(): Boolean = narrator.isPlaying()

	/** Compared against the live position rather than cleared as a flag, so a move of any kind invalidates it on its own. */
	private var spokenThroughPosition: Long? = null

	init {
		ttsManager.shouldAutoAdvance = { !shouldStopAfterFindMatch() }
		ttsManager.onSegmentTransition = {
			if (!shouldStopAfterFindMatch()) {
				transitionToNextContinuousSegment()
			}
		}
		ttsManager.onUtteranceCompleted = {
			if (!shouldStopAfterFindMatch()) {
				playNextContinuousSegment()
			} else {
				// The cursor stays on the match; without this, play would find the same paragraph and speak it again forever.
				spokenThroughPosition = _ttsPosition.value
				ttsManager.stop()
			}
		}
		ttsManager.onPlayCommand = { resumeTts() }
		ttsManager.onPauseCommand = { pauseTts() }
		ttsManager.onNextCommand = { playNextSegment() }
		ttsManager.onPrevCommand = { playPrevSegment() }
		narration.onPlayingChanged = { isPlaying -> ttsManager.setExternalPlaybackState(isPlaying) }
		narration.onSeekLanded = { elapsedMs -> announceAudioSeek(elapsedMs) }
		narration.onDetached = { lastAnnouncedAudioSource = null }
		narration.onClipChanged = { position ->
			// While browsing Find, tracking playback would drag the position off the exact match and race the next Find press; RecordedNarration still saves the audio position on every clip change.
			if (_currentNavUnit.value !is NavUnit.Find) {
				_ttsPosition.value = position
				refreshSegmentPreview()
				saveTtsPositionToConfig(position)
			}
		}
	}

	/** Doesn't save or move playback: a document just made active carries its own saved position. */
	internal fun setPosition(position: Long) {
		_ttsPosition.value = position
	}

	internal fun clearSegment() {
		_currentSegmentText.value = ""
	}

	internal fun follow(tab: DocumentTabState?) {
		if (tab != null) {
			ttsManager.currentDocumentTitle = tab.title.ifBlank { tab.fileName }
			ttsManager.currentDocumentAuthor = tab.author.ifBlank { "Unknown Author" }
			narration.attach(tab)
		} else {
			ttsManager.currentDocumentTitle = "Paperback"
			ttsManager.currentDocumentAuthor = "Unknown"
			narration.detach()
		}
	}

	/** Goes on at [tab]'s saved position once it is read in another version, whose text and recording are its own. */
	internal fun changeVersion(tab: DocumentTabState, wasPlaying: Boolean) {
		ttsManager.stop()
		ttsManager.currentDocumentTitle = tab.title.ifBlank { tab.fileName }
		ttsManager.currentDocumentAuthor = tab.author.ifBlank { "Unknown Author" }
		// A place in the old text, which the new one could happen to share.
		spokenThroughPosition = null
		_ttsPosition.value = tab.savedPosition
		narration.changeVersion(tab)
		refreshSegmentPreview()
		if (wasPlaying) {
			narrator.play()
		} else if (!settings.textMode.state.value) {
			scope.launch {
				// TalkBack hears of the Version control's new name a moment later, and the name belongs before the passage.
				delay(VERSION_NAME_DELAY_MS)
				announceNavigationCue(_currentSegmentText.value)
			}
		}
	}

	internal fun shutdown() {
		narration.detach()
		narration.shutdown()
		ttsManager.shutdown()
	}

	fun savePosition(session: DocumentSession, documentUri: String, scrollIndex: Int) {
		val position = session.positionFromLine((scrollIndex + 1).toLong())
		_ttsPosition.value = position
		scope.launch(Dispatchers.IO) {
			config.setDocumentPosition(documentUri, position)
			config.saveSoon()
		}
		if (!narration.isNarrating(documentUri) && ttsManager.isPaused.value) {
			ttsManager.stop()
		}
	}

	fun setNavUnit(unit: NavUnit) {
		_currentNavUnit.value = unit
		val stored = unit.toStored()
		val documentUri = activeTab()?.documentUri
		if (stored != null && documentUri != null) {
			scope.launch(Dispatchers.IO) {
				config.setDocumentNavigationUnit(documentUri, stored)
				config.saveSoon()
			}
		}
		// Global rather than per-document, and shared with desktop so the two agree about what "forward" means.
		if (unit is NavUnit.Time) {
			scope.launch(Dispatchers.IO) {
				config.setAppInt(AUDIO_SEEK_AMOUNT_KEY, unit.seconds)
				config.saveSoon()
			}
		}
	}

	/** An audio-only book's text only anchors the audio, so it gets seek amounts plus Section (one per audio file). */
	fun navUnitsFor(tab: DocumentTabState): List<NavUnit> {
		val segments = tab.session.getSupportedSegmentTypesFfi().map { NavUnit.Segment(it) }
		if (!tab.hasAudio) return segments
		val times = AUDIO_SEEK_AMOUNTS_SECONDS.map { NavUnit.Time(it) }
		if (tab.isAudioOnly) {
			return times + segments.filter { it.type == SegmentTypeFfi.SECTION }
		}
		return times + segments
	}

	// Only on a change of document, so that Find joining the list mid-search doesn't undo what the reader picked.
	private var navUnitRestoredFor: String? = null

	fun ensureNavUnitSupported(tab: DocumentTabState, units: List<NavUnit>) {
		if (navUnitRestoredFor != tab.documentUri) {
			navUnitRestoredFor = tab.documentUri
			val saved = config.getDocumentNavigationUnit(tab.documentUri)?.toNavUnit()
			if (saved != null && units.contains(saved)) {
				_currentNavUnit.value = saved
				return
			}
		}
		if (units.isEmpty() || units.contains(_currentNavUnit.value)) return
		val savedSeconds = config.getAppInt(AUDIO_SEEK_AMOUNT_KEY, DEFAULT_AUDIO_SEEK_SECONDS)
		_currentNavUnit.value = units.firstOrNull { it == NavUnit.Time(savedSeconds) } ?: units.first()
	}

	private fun navSegmentType(): SegmentTypeFfi =
		(_currentNavUnit.value as? NavUnit.Segment)?.type ?: SegmentTypeFfi.PARAGRAPH

	private fun shouldStopAfterFindMatch(): Boolean =
		_currentNavUnit.value is NavUnit.Find && settings.stopAfterFindMatch.state.value

	private fun seekAudioByNavUnit(forward: Boolean): Boolean {
		val unit = _currentNavUnit.value
		if (unit !is NavUnit.Time || activeTab()?.hasAudio != true) return false
		val deltaMs = unit.seconds * 1000L
		narration.seekRelativeMs(if (forward) deltaMs else -deltaMs)
		return true
	}

	/** True whenever Find is the unit, even with no query or no more matches, since prev/next have nothing else to fall back to. */
	private fun navigateByFind(forward: Boolean, speak: Boolean, announce: Boolean): Boolean {
		if (_currentNavUnit.value !is NavUnit.Find) return false
		val query = search.query.value
		val options = search.options.value
		val tab = activeTab() ?: return true
		if (query == null || options == null) return true
		val direction = if (forward) SegmentDirectionFfi.NEXT else SegmentDirectionFfi.PREVIOUS
		val step = tab.session.readingStep(_ttsPosition.value, StepUnitFfi.Find(query, options), direction)
		if (!step.found) {
			// TRANSLATORS: Announced when stepping to the next/previous Find match runs off the end of the document
			announcer(t("No more matches."))
			return true
		}
		landOn(step)
		val text = step.text
		if (tab.hasAudio) {
			narration.seekToPosition(step.position)
			if (speak) {
				narration.play()
			} else if (announce) {
				announceNavigationCue(text)
			}
		} else if (speak) {
			ttsManager.stop()
			speakShown(tab, text)
		} else if (announce) {
			if (ttsManager.isPaused.value) {
				ttsManager.stop()
			}
			announceNavigationCue(text)
		}
		return true
	}

	/** An audio-only book's clips carry placeholder durations, so it has no book-wide elapsed time and reads as an offset into the current file. */
	private fun announceAudioSeek(elapsedMs: Long) {
		val tab = activeTab() ?: return
		val cursor = tab.session.audioCursorAtElapsedFfi(elapsedMs)
		if (!cursor.found) return
		val clip = tab.session.audioClipFfi(cursor.clipIndex)
		if (!clip.found) return
		val time = formatDuration(if (tab.isAudioOnly) cursor.seekMs else elapsedMs)
		val fileChanged = lastAnnouncedAudioSource != clip.source
		lastAnnouncedAudioSource = clip.source
		val sectionTitle = tab.session.sectionTitleAt(clip.start)
		announcer(if (fileChanged && sectionTitle.isNotBlank()) "$sectionTitle, $time" else time)
	}

	fun togglePlayPause() {
		if (narrator.isPlaying()) narrator.pause() else narrator.play()
	}

	private fun saveTtsPositionToConfig(pos: Long) {
		val docUri = activeTab()?.documentUri ?: return
		scope.launch(Dispatchers.IO) {
			config.setDocumentPosition(docUri, pos)
			config.saveSoon()
		}
	}

	fun refreshSegmentPreview() {
		val tab = activeTab() ?: return
		// An audio-only buffer has no newlines, so its "paragraph" is the whole buffer and would pin the label to the first file's name.
		if (tab.isAudioOnly) {
			_currentSegmentText.value = tab.session.sectionTitleAt(_ttsPosition.value)
			return
		}
		val current = paragraphStep(tab, _ttsPosition.value, SegmentDirectionFfi.CURRENT)
		_currentSegmentText.value =
			if (current.found) current.text else paragraphStep(tab, _ttsPosition.value, SegmentDirectionFfi.NEXT).text
	}

	private fun speakCurrentSegment() {
		// Already heard this one through, so play means carry on rather than repeat it.
		if (spokenThroughPosition == _ttsPosition.value) {
			playNextContinuousSegment()
			return
		}
		val tab = activeTab() ?: return
		val segment = paragraphStep(tab, _ttsPosition.value, SegmentDirectionFfi.CURRENT)
		if (segment.found) {
			// Keep the exact match position so Find Next cannot land on that match again.
			if (_currentNavUnit.value !is NavUnit.Find) _ttsPosition.value = segment.position
			_currentSegmentText.value = segment.text
			saveTtsPositionToConfig(_ttsPosition.value)
			ttsManager.stop()
			speakShown(tab, segment.text)
		} else {
			playNextSegment()
		}
	}

	private fun navigateNarrationToSegment(position: Long, announceText: String, speak: Boolean, announce: Boolean) {
		narration.seekToPosition(position)
		if (speak) {
			narration.play()
		}
		// A section jump names the file it lands in, always and in full: with playback resuming there is otherwise no cue that anything moved.
		val bySection = (_currentNavUnit.value as? NavUnit.Segment)?.type == SegmentTypeFfi.SECTION
		if (bySection && announceText.isNotBlank()) {
			announcer(announceText)
		} else if (!speak && announce) {
			announceNavigationCue(announceText)
		}
	}

	private fun paragraphStep(tab: DocumentTabState, position: Long, direction: SegmentDirectionFfi): ReadingStepFfi =
		tab.session.readingStep(position, StepUnitFfi.Segment(SegmentTypeFfi.PARAGRAPH), direction)

	private fun landOn(step: ReadingStepFfi) {
		_ttsPosition.value = step.position
		_currentSegmentText.value = step.text
		saveTtsPositionToConfig(step.position)
	}

	/** Bypasses updateTtsPosition/speakCurrentSegment, which snap to the enclosing paragraph's start and would move a Find jump off its match. */
	fun jumpToFoundPosition(pos: Long, resume: Boolean) {
		val tab = activeTab() ?: return
		_ttsPosition.value = pos
		val text = paragraphStep(tab, pos, SegmentDirectionFfi.CURRENT).text
		_currentSegmentText.value = text
		saveTtsPositionToConfig(pos)
		if (tab.hasAudio) {
			narration.seekToPosition(pos)
			if (resume) {
				narration.play()
			}
			return
		}
		if (resume) {
			ttsManager.stop()
			speakShown(tab, text)
		} else if (ttsManager.isPaused.value) {
			// Otherwise a later resume would play the old paragraph's paused audio instead of the new position.
			ttsManager.stop()
		}
	}

	/** A bookmark's position, then in an audio-only book its time: moving the position seeks to the start of the chapter, so the time comes after. */
	fun jumpToBookmark(start: Long, audioMs: Long?, speak: Boolean) {
		val tab = activeTab() ?: return
		_ttsPosition.value = start
		refreshSegmentPreview()
		saveTtsPositionToConfig(start)
		if (tab.hasAudio) {
			narration.seekToPosition(start)
			if (audioMs != null) narration.seekToMs(audioMs)
			if (speak) narration.play()
			return
		}
		if (speak) {
			ttsManager.stop()
			speakShown(tab, _currentSegmentText.value)
		} else if (ttsManager.isPaused.value) {
			// Otherwise a later resume would play the old paragraph's paused audio instead of the new position.
			ttsManager.stop()
		}
	}

	fun playNextSegment(speak: Boolean = true, announce: Boolean = false) =
		stepSegment(SegmentDirectionFfi.NEXT, speak, announce)

	fun playPrevSegment(speak: Boolean = true, announce: Boolean = false) =
		stepSegment(SegmentDirectionFfi.PREVIOUS, speak, announce)

	private fun stepSegment(direction: SegmentDirectionFfi, speak: Boolean, announce: Boolean) {
		val forward = direction == SegmentDirectionFfi.NEXT
		if (navigateByFind(forward = forward, speak = speak, announce = announce)) return
		if (_currentNavUnit.value is NavUnit.Bookmark) {
			// Like Find, always handled: there's nothing for previous/next to fall back to.
			stepBookmark?.invoke(forward, speak, announce || !speak)
			return
		}
		if (seekAudioByNavUnit(forward = forward)) return
		val tab = activeTab() ?: return
		val step = tab.session.readingStep(_ttsPosition.value, StepUnitFfi.Segment(navSegmentType()), direction)
		if (!step.found) return
		landOn(step)
		if (tab.hasAudio) {
			navigateNarrationToSegment(step.position, step.text, speak, announce)
			return
		}
		if (speak) {
			speakShown(tab, step.text)
		} else {
			if (ttsManager.isPaused.value) {
				ttsManager.stop()
			}
			if (announce) {
				announceNavigationCue(step.text)
			}
		}
	}

	fun announceFoundMatch(pos: Long) {
		val tab = activeTab() ?: return
		announceNavigationCue(paragraphStep(tab, pos, SegmentDirectionFfi.CURRENT).text)
	}

	private fun announceNavigationCue(text: String) {
		val cue = text.trim().split(WHITESPACE_REGEX).take(5).joinToString(" ")
		announcer(cue)
	}

	/** [text] is what's shown at the reading position; a formula in it is spoken in words, however it's shown. */
	private fun speakShown(tab: DocumentTabState, text: String) {
		ttsManager.speak(tab.session.spokenText(_ttsPosition.value, text, ttsManager.voiceLanguage))
		precacheNextContinuousSegment()
	}

	private fun playNextContinuousSegment() {
		val tab = activeTab() ?: return
		val step = paragraphStep(tab, _ttsPosition.value, SegmentDirectionFfi.NEXT)
		if (step.found) {
			landOn(step)
			speakShown(tab, step.text)
		}
	}

	private fun transitionToNextContinuousSegment() {
		val tab = activeTab() ?: return
		val step = paragraphStep(tab, _ttsPosition.value, SegmentDirectionFfi.NEXT)
		if (step.found) {
			landOn(step)
			precacheNextContinuousSegment()
		}
	}

	private fun precacheNextContinuousSegment() {
		if (shouldStopAfterFindMatch()) return
		val tab = activeTab() ?: return
		val next = tab.session.readingAhead(_ttsPosition.value, ttsManager.voiceLanguage).next
		if (next.isNotEmpty()) {
			ttsManager.precache(next)
		}
	}

	fun pauseTts() {
		narrator.pause()
	}

	fun navigateByType(type: SegmentTypeFfi, direction: SegmentDirectionFfi) {
		val tab = activeTab() ?: return
		val step = tab.session.readingStep(_ttsPosition.value, StepUnitFfi.Segment(type), direction)
		if (step.found) {
			landOn(step)
			if (tab.hasAudio) {
				navigateNarrationToSegment(step.position, step.text, speak = true, announce = false)
				return
			}
			ttsManager.stop()
			speakShown(tab, step.text)
		}
	}

	fun resumeTts() {
		narrator.play()
	}

	/** An audio-only book is measured through its recording, since its text is one placeholder line per file and would weigh a two minute file the same as an hour long one. */
	fun progressPercent(): Int? {
		val tab = activeTab() ?: return null
		val session = tab.session
		val position = _ttsPosition.value
		if (!tab.isAudioOnly) return session.getStatusInfo(position).percentage
		val point = session.audioPointForPositionFfi(position)
		if (!point.found) return null
		val percent = session.audioProgressPercentFfi(point.timeMs)
		return if (percent >= 0) percent else null
	}

	fun updateTtsPosition(pos: Long) {
		_ttsPosition.value = pos
		refreshSegmentPreview()
		saveTtsPositionToConfig(pos)
		narrator.moveTo(pos)
	}

	/** The player's own time while it is attached to this book, which moves within a clip, else the time of the reading position's clip. */
	fun audioElapsedMs(): Long? {
		val tab = activeTab() ?: return null
		if (narration.isNarrating(tab.documentUri)) narration.resumePointMs()?.let { return it }
		val point = tab.session.audioPointForPositionFfi(_ttsPosition.value)
		return if (point.found) point.timeMs else null
	}

	private val _showsChapterProgress = MutableStateFlow(false)

	/** Whether the progress under the reading bar is the chapter's rather than the book's. */
	val showsChapterProgress: StateFlow<Boolean> = _showsChapterProgress.asStateFlow()

	/** Null only for a book that is all audio whose files' lengths aren't known, which has no chapter to measure. */
	fun chapterProgress(): ChapterProgressFfi? {
		val tab = activeTab() ?: return null
		return tab.session.chapterProgressFfi(_ttsPosition.value, audioElapsedMs() ?: -1L).takeIf { it.found }
	}

	/** Announces what it switched to, since TalkBack doesn't read a focused button again when its text changes. */
	fun toggleChapterProgress() {
		val chapter = if (_showsChapterProgress.value) null else chapterProgress()
		_showsChapterProgress.value = chapter != null
		val text = chapter?.let(::chapterProgressText) ?: bookProgressText()
		if (text.isNotEmpty()) announcer(text)
	}

	/** An audio-only book gives no percentage here, as on the screen. */
	private fun bookProgressText(): String {
		val tab = activeTab() ?: return ""
		val percent = if (tab.isAudioOnly) null else progressPercent()
		val time = audioElapsedMs()?.let { tab.session.audioTimeAnnouncementFfi(it) }?.ifEmpty { null }
		return listOfNotNull(percent?.let { t("{}% through", it.toString()) }, time).joinToString(", ")
	}

	fun seekAudioToMs(elapsedMs: Long): Boolean = narration.seekToMs(elapsedMs)

	/** False when file lengths aren't all known, so the caller maps through the text instead; the reading position follows from the clip the player reports. */
	fun seekAudioToPercent(percent: Int): Boolean {
		val tab = activeTab() ?: return false
		val targetMs = tab.session.audioElapsedForPercentFfi(percent)
		if (targetMs < 0) return false
		return narration.seekToMs(targetMs)
	}

	/** The Listen screen's Book progress slider: a recording seeks by its time, anything else moves to that share of the text, and speech carries on from there. */
	fun scrubToPercent(percent: Int) {
		val target = percent.coerceIn(0, MAX_PERCENT)
		if (seekAudioToPercent(target)) return
		val tab = activeTab() ?: return
		jumpToFoundPosition(tab.session.positionFromPercent(target), resume = ttsManager.isSpeaking.value)
	}

	/** A percent's place can round back to the percent it came from, so a TalkBack swipe goes on a little further until the book has moved. */
	fun stepPercent(delta: Int) {
		val start = progressPercent() ?: return
		for (distance in 1..MAX_STEP_TRIES) {
			val target = start + delta * distance
			if (target !in 0..MAX_PERCENT) return
			scrubToPercent(target)
			if (progressPercent() != start) return
		}
	}

	private companion object {
		const val MAX_PERCENT = 100
		const val VERSION_NAME_DELAY_MS = 400L
		const val MAX_STEP_TRIES = 3
		val WHITESPACE_REGEX = "\\s+".toRegex()
	}
}
