package dev.paperback.android.ui.components

import android.content.Intent
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.takeOrElse
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import dev.paperback.android.t
import dev.paperback.android.ui.dialogs.FormulaDialog
import dev.paperback.android.ui.state.DocumentTabState
import dev.paperback.android.ui.state.lineIndexFor
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.paperback.LinkAction
import uniffi.paperback.MarkerType
import uniffi.paperback.ReadingLayout
import uniffi.paperback.SearchOptionsFfi

/** Tall enough for a full-page illustration on a phone, short enough to leave its caption in view. */
private const val MAX_PICTURE_HEIGHT = 480

/** A picture's placeholder text becomes its caption, a little smaller than the text around it. */
private const val CAPTION_SCALE = 0.875f

/** Bold alone left a chapter title the same size as the prose under it, flattening the book's structure on screen. */
private val HEADING_SCALES = floatArrayOf(1.6f, 1.45f, 1.3f, 1.18f, 1.08f, 1f)

/** A line TalkBack is moved to, once: a line scrolled away and back is drawn anew, and mustn't take the focus again. */
class Landing(val lineIndex: Int) {
	internal var isDone = false
}

@Composable
fun DocumentTextView(
	docState: DocumentTabState,
	listState: LazyListState,
	readability: ReadabilityStyle,
	lineIndexToFocus: Int?,
	onLineIndexChange: (Int?) -> Unit,
	activeSearchQuery: String?,
	activeSearchOptions: SearchOptionsFfi?,
	onCloseSearch: () -> Unit,
	landing: Landing? = null,
	/** TalkBack actions for the line starting at a position, such as marking it with a bookmark. */
	lineActions: (Long) -> List<CustomAccessibilityAction> = { emptyList() }
) {
	val context = LocalContext.current
	val scope = rememberCoroutineScope()
	// Marked as the line to focus so a screen reader lands on it rather than wherever the list happened to stop.
	val goToPosition: (Long) -> Unit = { position ->
		val targetIndex = lineIndexFor(docState.session.lineFromPosition(position))
		scope.launch {
			listState.scrollToItem(targetIndex)
			onLineIndexChange(targetIndex)
		}
	}
	var formulaPage by remember { mutableStateOf<String?>(null) }
	formulaPage?.let { page -> FormulaDialog(page) { formulaPage = null } }
	val showFormula: (Long) -> Unit = { position -> formulaPage = docState.session.formulaPage(position, true) }
	val maxWidthPx = LocalWindowInfo.current.containerSize.width
	// Built off the main thread, since it walks every marker in the book; text shows straight away and pictures join it once this is ready.
	val pictures by produceState<ReadingPictures?>(null, docState.session) {
		val layout = withContext(Dispatchers.IO) { ReadingLayout(docState.session) }
		value = ReadingPictures(layout, maxWidthPx)
		awaitDispose { layout.close() }
	}
	var listModifier = Modifier.fillMaxSize().semantics { isTraversalGroup = true }
	if (readability.background.isSpecified) {
		listModifier = listModifier.background(readability.background)
	}
	LazyColumn(
		state = listState,
		modifier = listModifier,
		contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 16.dp)
	) {
		items(
			count = docState.lineCount.toInt(),
			key = { it }
		) { index ->
			val lineNum = (index + 1).toLong()
			val pos = docState.session.positionFromLine(lineNum)
			val lineText = docState.session.getLineText(pos).trimEnd()
			val markers = docState.session.getLineMarkers(lineNum)
			val loader = pictures
			val mayHavePicture = markers.any { it.mtype == MarkerType.IMAGE } && markers.none { it.mtype == MarkerType.LINK }
			val picture = if (mayHavePicture && loader != null) {
				val loaded by produceState(loader.cached(pos), loader, pos) {
					if (value == null) value = loader.load(pos)
				}
				loaded
			} else {
				null
			}
			// Decorative: the placeholder under it, which TalkBack reads, already says what it shows.
			if (picture != null) {
				Image(
					bitmap = picture,
					contentDescription = null,
					contentScale = ContentScale.Fit,
					modifier = Modifier
						.fillMaxWidth()
						.heightIn(max = MAX_PICTURE_HEIGHT.dp)
						.padding(top = readability.paragraphSpacing)
				)
			}
			if (lineText.isNotBlank()) {
				val bringIntoViewRequester = remember { BringIntoViewRequester() }
				var isTemporaryFocusTarget by remember { mutableStateOf(lineIndexToFocus == index) }
				LaunchedEffect(lineIndexToFocus) {
					if (lineIndexToFocus == index) {
						isTemporaryFocusTarget = true
					}
				}
				var textModifier = Modifier
					.fillMaxWidth()
					.padding(vertical = readability.paragraphSpacing)
					.semantics(mergeDescendants = true) {}
				var isHeading = false
				var headingLevel = 0
				// "[Image: ...]" and "[Table]: ..." placeholders in the body face read as leaked markup; restyled only, since the wording is what a screen reader speaks.
				val asideStyle = SpanStyle(
					fontStyle = FontStyle.Italic,
					color = readability.textStyle.color.takeOrElse { MaterialTheme.colorScheme.onSurfaceVariant }
				)
				val annotatedString = buildAnnotatedString {
					var currentIdx = 0
					val sortedMarkers = markers.sortedBy { it.position }
					sortedMarkers.forEach { marker ->
						val markerHeadingLevel = headingLevelOf(marker.mtype)
						if (markerHeadingLevel != null) {
							isHeading = true
							headingLevel = markerHeadingLevel
						}
						when (marker.mtype) {
							MarkerType.LINK -> {
								val markerStartInLine = lineText.utf16Index((marker.position - pos).toInt())
								val markerTextLength = marker.text.length
								if (markerStartInLine > currentIdx) {
									append(lineText.substring(currentIdx, markerStartInLine.coerceAtMost(lineText.length)))
									currentIdx = markerStartInLine
								}
								if (currentIdx < lineText.length) {
									val linkEnd = (currentIdx + markerTextLength).coerceAtMost(lineText.length)
									val linkText = lineText.substring(currentIdx, linkEnd)
									val linkAnnotation = LinkAnnotation.Clickable(
										tag = marker.position.toString(),
										styles = TextLinkStyles(
											style = SpanStyle(
												color = MaterialTheme.colorScheme.primary,
												textDecoration = TextDecoration.Underline
											)
										)
									) {
										val result = docState.session.activateLink(marker.position)
										if (result.found) {
											when (result.action) {
												LinkAction.EXTERNAL -> {
													val intent = Intent(Intent.ACTION_VIEW, result.url.toUri())
													context.startActivity(intent)
												}
												LinkAction.INTERNAL -> goToPosition(result.offset)
												else -> {}
											}
										}
									}
									withLink(linkAnnotation) {
										append(linkText)
									}
									currentIdx = linkEnd
								}
							}
							MarkerType.IMAGE, MarkerType.FIGURE, MarkerType.TABLE -> {
								val markerStartInLine = lineText.utf16Index((marker.position - pos).toInt())
								if (markerStartInLine > currentIdx) {
									append(lineText.substring(currentIdx, markerStartInLine.coerceAtMost(lineText.length)))
									currentIdx = markerStartInLine
								}
								if (currentIdx < lineText.length) {
									// A table's span counts the newline that ends its line, so it can reach past this line's text.
									val markerEnd = lineText.utf16Index((marker.position - pos + marker.length).toInt())
									if (markerEnd > currentIdx) {
										withStyle(asideStyle) { append(lineText.substring(currentIdx, markerEnd)) }
										currentIdx = markerEnd
									}
								}
							}
							else -> {}
						}
					}
					if (currentIdx < lineText.length) {
						append(lineText.substring(currentIdx))
					}
				}
				if (isHeading) {
					textModifier = textModifier.semantics {
						heading()
						if (headingLevel > 0) {
							// TRANSLATORS: TalkBack state of a heading line in the document; {} is its level number
							stateDescription = t("Heading {}", headingLevel.toString())
						}
					}
				}
				if (isTemporaryFocusTarget) {
					textModifier = textModifier.bringIntoViewRequester(bringIntoViewRequester).focusable()
				}
				if (landing?.lineIndex == index) {
					val focus = remember { FocusRequester() }
					textModifier = textModifier.focusRequester(focus).focusable()
					LaunchedEffect(landing) {
						if (!landing.isDone) {
							focus.requestFocusOnceSettled()
							landing.isDone = true
						}
					}
				}
				val currentOptions = activeSearchOptions
				val currentQuery = activeSearchQuery
				val searchActions = if (currentQuery != null && currentOptions != null) {
					listOf(
						// TRANSLATORS: Accessibility action on a text line to jump to the next search match
						CustomAccessibilityAction(t("Find Next")) {
							val nextLine = (index + 2).toLong().coerceAtMost(docState.lineCount)
							val searchPos = docState.session.positionFromLine(nextLine)
							val res = docState.session.searchFfi(currentQuery, searchPos, currentOptions.copy(forward = true))
							if (res.found) goToPosition(res.position)
							true
						},
						// TRANSLATORS: Accessibility action on a text line to jump to the previous search match
						CustomAccessibilityAction(t("Find Previous")) {
							val searchPos = docState.session.positionFromLine((index + 1).toLong())
							val res = docState.session.searchFfi(currentQuery, searchPos, currentOptions.copy(forward = false))
							if (res.found) goToPosition(res.position)
							true
						},
						// TRANSLATORS: Accessibility action on a text line to dismiss the in-document search
						CustomAccessibilityAction(t("Close Search")) {
							onCloseSearch()
							true
						}
					)
				} else {
					emptyList()
				}
				val formulas = markers.filter { it.mtype == MarkerType.FORMULA && it.reference.isNotEmpty() }.map { marker ->
					val start = lineText.utf16Index((marker.position - pos).toInt())
					val end = lineText.utf16Index((marker.position - pos + marker.length).toInt())
					marker.position to (start until end)
				}
				val formulaActions = formulas.map { (position, span) ->
					val name = if (formulas.size == 1) {
						// TRANSLATORS: Accessibility action on a paragraph holding a formula, opening it on its own, drawn as math
						t("Show Formula")
					} else {
						// TRANSLATORS: Accessibility action on a paragraph holding several formulas, opening one on its own, drawn as math; {} is that formula as the text shows it
						t("Show Formula: {}", lineText.substring(span.first, span.last + 1))
					}
					CustomAccessibilityAction(name) {
						showFormula(position)
						true
					}
				}
				var textLayout by remember { mutableStateOf<TextLayoutResult?>(null) }
				// A line with links leaves taps to them, and its formulas to the TalkBack action.
				if (formulas.isNotEmpty() && markers.none { it.mtype == MarkerType.LINK }) {
					textModifier = textModifier.pointerInput(formulas) {
						detectTapGestures { offset ->
							val at = textLayout?.getOffsetForPosition(offset) ?: return@detectTapGestures
							formulas.firstOrNull { at in it.second }?.let { showFormula(it.first) }
						}
					}
				}
				val allActions = formulaActions + searchActions + lineActions(pos)
				if (allActions.isNotEmpty()) {
					textModifier = textModifier.semantics { customActions = allActions }
				}
				val textStyle = if (isHeading) {
					// Leaving line height at the body value crowds the lines of a heading that wraps.
					val scale = HEADING_SCALES[(headingLevel - 1).coerceIn(HEADING_SCALES.indices)]
					readability.textStyle.copy(
						fontWeight = FontWeight.Bold,
						fontSize = readability.textStyle.fontSize * scale,
						lineHeight = readability.textStyle.lineHeight * scale
					)
				} else if (picture != null) {
					readability.textStyle.copy(fontSize = readability.textStyle.fontSize * CAPTION_SCALE, textAlign = TextAlign.Center)
				} else {
					readability.textStyle
				}
				Text(
					text = annotatedString,
					style = textStyle,
					modifier = textModifier,
					onTextLayout = { textLayout = it }
				)
				if (isTemporaryFocusTarget) {
					LaunchedEffect(Unit) {
						try {
							bringIntoViewRequester.bringIntoView()
						} catch (_: CancellationException) {
							// A newer bringIntoView interrupts this one, and the line still has to stop being the focus target.
						}
						isTemporaryFocusTarget = false
						if (lineIndexToFocus == index) {
							onLineIndexChange(null)
						}
					}
				}
			}
		}
	}
}

// Core positions count Unicode scalars, Kotlin strings UTF-16 units, so anything astral earlier in the line shifted a span left.
private fun String.utf16Index(scalars: Int): Int {
	var index = 0
	var counted = 0
	while (counted < scalars && index < length) {
		index += Character.charCount(codePointAt(index))
		counted++
	}
	return index
}
