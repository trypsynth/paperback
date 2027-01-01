package dev.paperback.android.ui.screens

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.speech.tts.Voice
import androidx.annotation.RequiresApi
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.*
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.paperback.android.t
import dev.paperback.android.tts.MAX_PARAGRAPH_PAUSE_MS
import dev.paperback.android.tts.MIN_PARAGRAPH_PAUSE_MS
import dev.paperback.android.tts.PARAGRAPH_PAUSE_STEP_MS
import dev.paperback.android.ui.components.PickerMenuItem
import dev.paperback.android.ui.components.pickerAnchorColors
import dev.paperback.android.ui.components.requestFocusIfPlaced
import dev.paperback.android.ui.state.MainScreenViewModel
import dev.paperback.android.ui.state.ReaderSettings
import uniffi.paperback.MathForm
import uniffi.paperback.PageLayout
import kotlin.math.roundToInt

private val MIN_SCALE = ReaderSettings.MIN_TEXT_SCALE_PERCENT.toFloat()

private val MAX_SCALE = ReaderSettings.MAX_TEXT_SCALE_PERCENT.toFloat()

private const val SCALE_STEPS =
	(ReaderSettings.MAX_TEXT_SCALE_PERCENT - ReaderSettings.MIN_TEXT_SCALE_PERCENT) /
		ReaderSettings.TEXT_SCALE_PERCENT_STEP - 1

private fun snapScale(value: Float): Int = (value / ReaderSettings.TEXT_SCALE_PERCENT_STEP).roundToInt() *
	ReaderSettings.TEXT_SCALE_PERCENT_STEP

private val PERCENT_RANGE = 0f..100f

/** One step per whole percent, so TalkBack's swipe-to-adjust moves by one rather than jumping. */
private const val PERCENT_ACCESSIBILITY_STEPS = 99

private val PAUSE_RANGE = MIN_PARAGRAPH_PAUSE_MS.toFloat()..MAX_PARAGRAPH_PAUSE_MS.toFloat()

private const val PAUSE_STEPS = (MAX_PARAGRAPH_PAUSE_MS - MIN_PARAGRAPH_PAUSE_MS) / PARAGRAPH_PAUSE_STEP_MS - 1

/** The readability choices share the desktop's index meanings, so the stored index is the setting. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun ChoiceSetting(label: String, options: List<String>, selectedIndex: Int, onSelect: (Int) -> Unit) {
	var expanded by remember { mutableStateOf(false) }
	val selectedLabel = options.getOrElse(selectedIndex) { options.first() }
	ExposedDropdownMenuBox(
		expanded = expanded,
		onExpandedChange = { expanded = it }
	) {
		OutlinedButton(
			onClick = { expanded = true },
			colors = pickerAnchorColors(),
			modifier = Modifier.menuAnchor(type = ExposedDropdownMenuAnchorType.PrimaryNotEditable).fillMaxWidth()
		) {
			Text("$label: $selectedLabel", modifier = Modifier.weight(1f))
			ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded)
		}
		ExposedDropdownMenu(
			expanded = expanded,
			onDismissRequest = { expanded = false }
		) {
			options.forEachIndexed { index, option ->
				PickerMenuItem(label = option, selected = index == selectedIndex) {
					onSelect(index)
					expanded = false
				}
			}
		}
	}
}

/** Label and percentage are merged so TalkBack reads one control rather than a heading and a slider separately. */
@Composable
private fun PercentSetting(label: String, percentage: Int, onChange: (Int) -> Unit) {
	Column(
		modifier = Modifier.clearAndSetSemantics {
			contentDescription = label
			stateDescription = t("{} percent", percentage.toString())
			progressBarRangeInfo = ProgressBarRangeInfo(
				current = percentage.toFloat(),
				range = PERCENT_RANGE,
				steps = PERCENT_ACCESSIBILITY_STEPS
			)
			setProgress { targetValue ->
				onChange(targetValue.roundToInt())
				true
			}
		}
	) {
		Text("$label: $percentage%", style = MaterialTheme.typography.labelLarge)
		// Deprecated in Compose 1.13. Moving to its replacement changes what TalkBack reads, so that waits until after 1.2, when there is time to try it.
		@Suppress("DEPRECATION")
		Slider(
			value = percentage.toFloat(),
			onValueChange = { onChange(it.roundToInt()) },
			valueRange = PERCENT_RANGE,
			steps = 0
		)
	}
}

@RequiresApi(Build.VERSION_CODES.TIRAMISU)
@Composable
private fun LanguageRow() {
	val context = LocalContext.current
	val locale = LocalConfiguration.current.locales[0]
	val current = locale.getDisplayLanguage(locale).replaceFirstChar { it.titlecase(locale) }
	Column(
		modifier = Modifier
			.fillMaxWidth()
			.clickable(role = Role.Button) {
				context
					.startActivity(Intent(Settings.ACTION_APP_LOCALE_SETTINGS, Uri.fromParts("package", context.packageName, null)))
			}.padding(vertical = 8.dp)
	) {
		Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
			// TRANSLATORS: Settings row showing the language Paperback is shown in; choosing it opens Paperback's page in the system Settings app, where the language can be changed
			Text(t("Language"))
			Text(current, color = MaterialTheme.colorScheme.onSurfaceVariant)
		}
		// TRANSLATORS: Footer under the Language row in Settings, explaining where it leads
		Text(
			t("Opens Paperback in the Settings app, where its language can be changed."),
			style = MaterialTheme.typography.bodySmall,
			color = MaterialTheme.colorScheme.onSurfaceVariant
		)
	}
}

/** The engine's name for a voice rarely says its language in words, and with every language listed the reader needs it; the system names the language in the reader's own. */
private fun voiceLabel(voice: Voice): String = "${voice.locale.displayName}: ${voice.name}"

@Composable
private fun SpeechDictionaryRow(modifier: Modifier, onOpen: () -> Unit) {
	Column(modifier = modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onOpen).padding(vertical = 8.dp)) {
		// TRANSLATORS: Settings row opening the speech dictionary, the rules that change how words are read aloud
		Text(t("Speech Dictionary"))
		// TRANSLATORS: Footer under the Speech Dictionary row in Settings, explaining what its rules do
		Text(
			t("Change how words are read aloud, without changing the document."),
			style = MaterialTheme.typography.bodySmall,
			color = MaterialTheme.colorScheme.onSurfaceVariant
		)
	}
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsScreen(
	viewModel: MainScreenViewModel = viewModel(),
	onOpenSpeechDictionary: () -> Unit,
	onDismiss: () -> Unit
) {
	val settings = viewModel.settings
	val restorePreviousDocuments by settings.restorePreviousDocuments.state.collectAsStateWithLifecycle()
	val useInAppFileBrowser by settings.useInAppFileBrowser.state.collectAsStateWithLifecycle()
	val swipeUpMovesForward by settings.swipeUpMovesForward.state.collectAsStateWithLifecycle()
	val hidePrevNextButtons by settings.hidePrevNextButtons.state.collectAsStateWithLifecycle()
	val stopAfterFindMatch by settings.stopAfterFindMatch.state.collectAsStateWithLifecycle()
	val textScalePercent by settings.textScalePercent.state.collectAsStateWithLifecycle()
	val lineSpacing by settings.lineSpacing.state.collectAsStateWithLifecycle()
	val paragraphSpacing by settings.paragraphSpacing.state.collectAsStateWithLifecycle()
	val textAlignment by settings.textAlignment.state.collectAsStateWithLifecycle()
	val highContrastText by settings.highContrastText.state.collectAsStateWithLifecycle()
	val paperPage by settings.paperPage.state.collectAsStateWithLifecycle()
	val readingFont by settings.readingFont.state.collectAsStateWithLifecycle()
	val pageLayout by settings.pageLayout.state.collectAsStateWithLifecycle()
	val hideImages by settings.hideImages.state.collectAsStateWithLifecycle()
	val removeBlankLines by settings.removeBlankLines.state.collectAsStateWithLifecycle()
	val mathForm by settings.mathForm.state.collectAsStateWithLifecycle()
	val currentSpeechRate by viewModel.ttsManager.currentSpeechRate.collectAsStateWithLifecycle()
	val currentPitch by viewModel.ttsManager.currentPitch.collectAsStateWithLifecycle()
	val paragraphPauseMs by viewModel.ttsManager.paragraphPauseMs.collectAsStateWithLifecycle()
	val availableVoices by viewModel.ttsManager.availableVoices.collectAsStateWithLifecycle()
	val currentVoice by viewModel.ttsManager.currentVoice.collectAsStateWithLifecycle()
	val currentEngineName by viewModel.ttsManager.currentEngineName.collectAsStateWithLifecycle()
	val engines = viewModel.ttsManager.getAvailableEngines()
	val currentEngine = currentEngineName ?: viewModel.ttsManager.getDefaultEngine()

	var engineExpanded by remember { mutableStateOf(false) }
	var voiceExpanded by remember { mutableStateOf(false) }
	// Saved across the trip, so coming back lands on the row that left rather than the top of Settings.
	var openedSpeechDictionary by rememberSaveable { mutableStateOf(false) }
	val speechDictionaryFocus = remember { FocusRequester() }
	LaunchedEffect(Unit) {
		if (openedSpeechDictionary) {
			openedSpeechDictionary = false
			speechDictionaryFocus.requestFocusIfPlaced()
		}
	}

	Surface(
		modifier = Modifier.fillMaxSize().semantics { paneTitle = t("Settings") },
		color = MaterialTheme.colorScheme.surface
	) {
		Column(modifier = Modifier.fillMaxSize()) {
			TopAppBar(
				title = {
					// TRANSLATORS: Title of the app settings screen
					Text(t("Settings"))
				},
				navigationIcon = {
					IconButton(onClick = onDismiss) {
						// TRANSLATORS: Accessibility label for the back button that leaves the settings screen
						Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = t("Back"))
					}
				}
			)
			Column(
				modifier = Modifier
					.fillMaxSize()
					.verticalScroll(rememberScrollState())
					.padding(16.dp)
					// Otherwise Play Sample sits under the navigation bar; the top bar pads itself.
					.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom))
			) {
				// TRANSLATORS: Section heading for general (non-speech) settings
				Text(
					t("General"),
					style = MaterialTheme.typography.titleMedium,
					modifier = Modifier.padding(bottom = 8.dp).semantics { heading() }
				)

				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = restorePreviousDocuments,
							onValueChange = { settings.restorePreviousDocuments.set(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Settings switch: reopen the last-read book automatically on launch
					Text(t("Restore last open book"), modifier = Modifier.weight(1f))
					Switch(
						checked = restorePreviousDocuments,
						onCheckedChange = null
					)
				}
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = useInAppFileBrowser,
							onValueChange = { settings.useInAppFileBrowser.set(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Settings switch: use the app's built-in file browser instead of the system document picker
					Text(t("Use in-app file browser (requires All Files permission)"), modifier = Modifier.weight(1f))
					Switch(
						checked = useInAppFileBrowser,
						onCheckedChange = null
					)
				}
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = swipeUpMovesForward,
							onValueChange = { settings.swipeUpMovesForward.set(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Settings switch: choose whether swiping up in the reading view moves forward or backward
					Text(t("Swipe up moves forward"), modifier = Modifier.weight(1f))
					Switch(
						checked = swipeUpMovesForward,
						onCheckedChange = null
					)
				}
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = hidePrevNextButtons,
							onValueChange = { settings.hidePrevNextButtons.set(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Settings switch that removes the reading bar's previous/next buttons from the screen reader's swipe order, since the play button's swipe up/down does the same thing
					Text(t("Hide previous and next buttons"), modifier = Modifier.weight(1f))
					Switch(
						checked = hidePrevNextButtons,
						onCheckedChange = null
					)
				}
				// TRANSLATORS: Explanation shown under the "Swipe up moves forward" switch
				Text(
					t("With TalkBack, swipe up on the play button to move forward, or down to move back."),
					style = MaterialTheme.typography.bodySmall,
					color = MaterialTheme.colorScheme.onSurfaceVariant
				)
				Spacer(modifier = Modifier.height(16.dp))
				ChoiceSetting(
					// TRANSLATORS: Label for the picker choosing how the pages of PDF and XPS documents are put in reading order and paragraphs, for documents without a page layout of their own
					label = t("Page layout of PDF and XPS documents"),
					options = listOf(
						// TRANSLATORS: Page layout choice in Settings: PDF and XPS pages are read in the order the document gives, from its tags where it has them, with wrapped lines joined into paragraphs
						t("Automatic"),
						// TRANSLATORS: Page layout choice in Settings: the document's own reading order is ignored and the columns of each page are found from where the text sits, then read one after the other. It suits documents whose text is read out of order, such as two-column layouts
						t("By columns, ignoring the document's own order"),
						// TRANSLATORS: Page layout choice in Settings: like reading by columns, but every line is kept apart instead of joined into paragraphs, which suits code, poetry and lists of clauses whose line breaks are the content
						t("By columns, keeping every line apart"),
						// TRANSLATORS: Page layout choice in Settings: PDF and XPS pages are read in the order the document gives, like Automatic, but every line is kept apart instead of joined into paragraphs. No columns are looked for, so a table whose cells wrap over several lines keeps each cell together
						t("In the document's own order, keeping every line apart")
					),
					selectedIndex = PageLayout.entries.indexOf(pageLayout),
					onSelect = { viewModel.setPageLayout(PageLayout.entries[it]) }
				)
				ChoiceSetting(
					// TRANSLATORS: Label for the picker choosing how the math formulas in documents are written in the text
					label = t("Show math as"),
					options = MathForm.entries.map {
						when (it) {
							// TRANSLATORS: Choice for "Show math as": formulas are written in AsciiMath, a plain text notation, such as x^2 + 1/2. AsciiMath is a name; don't translate it
							MathForm.ASCII_MATH -> t("AsciiMath")

							// TRANSLATORS: Choice for "Show math as": formulas are written out in words, such as "x squared plus one half"
							MathForm.WORDS -> t("Plain words")

							// TRANSLATORS: Choice for "Show math as": formulas are written in Nemeth Code, the braille code for math used mainly in the United States, in Unicode braille
							MathForm.NEMETH -> t("Nemeth braille")

							// TRANSLATORS: Choice for "Show math as": formulas are written in Unified English Braille, in Unicode braille
							MathForm.UEB -> t("Unified English Braille")
						}
					},
					selectedIndex = MathForm.entries.indexOf(mathForm),
					onSelect = { viewModel.setMathForm(MathForm.entries[it]) }
				)
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = hideImages,
							onValueChange = { viewModel.setHideImages(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Settings switch that leaves the pictures and figures of a document, and their descriptions, out of the text, so reading doesn't stop at them. Scanned pages and comic pages keep theirs, since there the picture is the page. Bookmarks stay where they are either way.
					Text(t("Hide images and figures"), modifier = Modifier.weight(1f))
					Switch(
						checked = hideImages,
						onCheckedChange = null
					)
				}
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = removeBlankLines,
							onValueChange = { viewModel.setRemoveBlankLines(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Settings switch that leaves every blank line out of plain text and RTF documents. With it off, several blank lines in a row are shown as one. Bookmarks stay where they are either way. TXT and RTF are file formats; don't translate them
					Text(t("Remove blank lines from TXT and RTF documents"), modifier = Modifier.weight(1f))
					Switch(
						checked = removeBlankLines,
						onCheckedChange = null
					)
				}
				// Per-app languages only exist from Android 13; before that the only language is the phone's.
				if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
					LanguageRow()
				}

				Spacer(modifier = Modifier.height(24.dp))
				// TRANSLATORS: Section header in Settings grouping controls for how document text is displayed
				Text(
					t("Readability"),
					style = MaterialTheme.typography.titleMedium,
					modifier = Modifier.padding(bottom = 8.dp).semantics { heading() }
				)

				// TRANSLATORS: Row label for the control that scales the size of document text
				val textSizeLabel = t("Text Size")
				Column(
					modifier = Modifier.clearAndSetSemantics {
						contentDescription = textSizeLabel
						stateDescription = t("{} percent", textScalePercent.toString())
						progressBarRangeInfo = ProgressBarRangeInfo(
							current = textScalePercent.toFloat(),
							range = MIN_SCALE..MAX_SCALE,
							steps = SCALE_STEPS
						)
						setProgress { targetValue ->
							settings.textScalePercent.set(snapScale(targetValue))
							true
						}
					}
				) {
					Text("$textSizeLabel: $textScalePercent%", style = MaterialTheme.typography.labelLarge)
					// Ticks at this many steps read as a dotted line; snapScale and the semantics step count above do the stepping instead.
					// Deprecated in Compose 1.13. Moving to its replacement changes what TalkBack reads, so that waits until after 1.2, when there is time to try it.
					@Suppress("DEPRECATION")
					Slider(
						value = textScalePercent.toFloat(),
						onValueChange = { settings.textScalePercent.set(snapScale(it)) },
						valueRange = MIN_SCALE..MAX_SCALE,
						steps = 0
					)
				}
				Spacer(modifier = Modifier.height(16.dp))
				ChoiceSetting(
					// TRANSLATORS: Label for the picker choosing how much space sits between lines of text
					label = t("Line Spacing"),
					options = listOf(
						// TRANSLATORS: Default spacing option, shown in the line and paragraph spacing pickers
						t("Normal"),
						// TRANSLATORS: 1.5x line spacing option
						t("1.5×"),
						// TRANSLATORS: Double line spacing option
						t("Double")
					),
					selectedIndex = lineSpacing,
					onSelect = { settings.lineSpacing.set(it) }
				)
				Spacer(modifier = Modifier.height(16.dp))
				ChoiceSetting(
					// TRANSLATORS: Label for the picker choosing how much space sits between paragraphs
					label = t("Paragraph Spacing"),
					options = listOf(
						t("Normal"),
						// TRANSLATORS: Relaxed paragraph spacing option
						t("Relaxed"),
						// TRANSLATORS: Wide paragraph spacing option
						t("Wide")
					),
					selectedIndex = paragraphSpacing,
					onSelect = { settings.paragraphSpacing.set(it) }
				)
				Spacer(modifier = Modifier.height(16.dp))
				ChoiceSetting(
					// TRANSLATORS: Label for the picker choosing how document text is aligned
					label = t("Alignment"),
					options = listOf(
						// TRANSLATORS: Left text alignment option
						t("Left"),
						// TRANSLATORS: Center text alignment option
						t("Center"),
						// TRANSLATORS: Right text alignment option
						t("Right"),
						// TRANSLATORS: Justified text alignment option
						t("Justify")
					),
					selectedIndex = textAlignment,
					onSelect = { settings.textAlignment.set(it) }
				)
				Spacer(modifier = Modifier.height(16.dp))
				ChoiceSetting(
					// TRANSLATORS: Label for the picker choosing the typeface of book text
					label = t("Font"),
					options = listOf(
						// TRANSLATORS: Font option using the phone's own sans-serif typeface
						t("System"),
						// TRANSLATORS: Font option using a serif typeface, as printed books do
						t("Serif")
					),
					selectedIndex = readingFont,
					onSelect = { settings.readingFont.set(it) }
				)
				Spacer(modifier = Modifier.height(8.dp))
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = paperPage,
							onValueChange = { settings.paperPage.set(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Toggle that gives the reading page a warm, paper-like tone in place of plain white or black
					Text(t("Paper Page"), modifier = Modifier.weight(1f))
					Switch(
						checked = paperPage,
						onCheckedChange = null
					)
				}
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = highContrastText,
							onValueChange = { settings.highContrastText.set(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					// TRANSLATORS: Toggle that renders document text in pure black on white, or white on black
					Text(t("High Contrast Text"), modifier = Modifier.weight(1f))
					Switch(
						checked = highContrastText,
						onCheckedChange = null
					)
				}

				Spacer(modifier = Modifier.height(24.dp))
				// TRANSLATORS: Section heading for text-to-speech (read-aloud) settings
				Text(
					t("Text-to-Speech"),
					style = MaterialTheme.typography.titleMedium,
					modifier = Modifier.padding(bottom = 8.dp).semantics { heading() }
				)

				ExposedDropdownMenuBox(
					expanded = engineExpanded,
					onExpandedChange = { engineExpanded = it }
				) {
					OutlinedButton(
						onClick = { engineExpanded = true },
						colors = pickerAnchorColors(),
						modifier = Modifier.menuAnchor(type = ExposedDropdownMenuAnchorType.PrimaryNotEditable).fillMaxWidth()
					) {
						// TRANSLATORS: Value shown when a setting is following the system/engine default
						val selectedName = engines.find { it.name == currentEngine }?.label ?: currentEngine ?: t("Default")
						// TRANSLATORS: Label for the dropdown choosing which text-to-speech engine to speak with
						Text("${t("Speech Engine")}: $selectedName", modifier = Modifier.weight(1f))
						ExposedDropdownMenuDefaults.TrailingIcon(expanded = engineExpanded)
					}
					ExposedDropdownMenu(
						expanded = engineExpanded,
						onDismissRequest = { engineExpanded = false }
					) {
						engines.forEach { engine ->
							PickerMenuItem(label = engine.label, selected = engine.name == currentEngine) {
								viewModel.ttsManager.setEngine(engine.name)
								engineExpanded = false
							}
						}
					}
				}
				Spacer(modifier = Modifier.height(16.dp))
				val isSystemDefault = currentEngine == dev.paperback.android.tts.TtsManager.SYSTEM_DEFAULT
				// Code Factory's Vocalizer reports no voices, which used to open an empty menu; one voice is no choice either.
				val canChooseVoice = !isSystemDefault && availableVoices.size > 1
				ExposedDropdownMenuBox(
					expanded = voiceExpanded,
					onExpandedChange = { if (canChooseVoice) voiceExpanded = it }
				) {
					val voiceName = (currentVoice ?: availableVoices.singleOrNull())?.let(::voiceLabel) ?: t("Default")
					OutlinedButton(
						onClick = { if (canChooseVoice) voiceExpanded = true },
						colors = pickerAnchorColors(),
						modifier = Modifier
							.menuAnchor(type = ExposedDropdownMenuAnchorType.PrimaryNotEditable)
							.fillMaxWidth()
							.then(
								if (canChooseVoice) {
									Modifier
								} else {
									// Say why it cannot be opened, rather than leaving it to read as an ordinary button that does nothing.
									Modifier.semantics {
										stateDescription = if (isSystemDefault) {
											t("System Default")
										} else {
											// TRANSLATORS: TalkBack value announced on the voice picker when the chosen engine offers nothing to choose between
											t("No other voices")
										}
									}
								}
							),
						enabled = canChooseVoice
					) {
						// TRANSLATORS: Label for the dropdown choosing which text-to-speech voice to speak with
						Text("${t("Voice")}: $voiceName", modifier = Modifier.weight(1f))
						ExposedDropdownMenuDefaults.TrailingIcon(expanded = voiceExpanded)
					}
					ExposedDropdownMenu(
						expanded = voiceExpanded,
						onDismissRequest = { voiceExpanded = false }
					) {
						availableVoices.forEach { voice ->
							PickerMenuItem(label = voiceLabel(voice), selected = voice.name == currentVoice?.name) {
								viewModel.ttsManager.setVoice(voice)
								voiceExpanded = false
							}
						}
					}
				}
				Spacer(modifier = Modifier.height(16.dp))
				PercentSetting(
					// TRANSLATORS: TalkBack label for the speech rate slider
					label = t("Speech Rate"),
					percentage = currentSpeechRate,
					onChange = { viewModel.ttsManager.setSpeechRate(it) }
				)
				Spacer(modifier = Modifier.height(16.dp))
				PercentSetting(
					// TRANSLATORS: TalkBack label for the speech pitch slider
					label = t("Pitch"),
					percentage = currentPitch,
					onChange = { viewModel.ttsManager.setPitch(it) }
				)
				Spacer(modifier = Modifier.height(16.dp))
				// TRANSLATORS: Row label for the setting that adds silence between paragraphs when reading aloud
				val paragraphPauseLabel = t("Paragraph Pause")
				// TRANSLATORS: Value of the paragraph pause setting; {} is a number of milliseconds
				val paragraphPauseValue = t("{} ms", paragraphPauseMs.toString())
				Column(
					modifier = Modifier.clearAndSetSemantics {
						contentDescription = paragraphPauseLabel
						stateDescription = paragraphPauseValue
						progressBarRangeInfo = ProgressBarRangeInfo(
							current = paragraphPauseMs.toFloat(),
							range = PAUSE_RANGE,
							steps = PAUSE_STEPS
						)
						setProgress { targetValue ->
							viewModel.ttsManager.setParagraphPause(targetValue.roundToInt())
							true
						}
					}
				) {
					Text("$paragraphPauseLabel: $paragraphPauseValue", style = MaterialTheme.typography.labelLarge)
					// Deprecated in Compose 1.13. Moving to its replacement changes what TalkBack reads, so that waits until after 1.2, when there is time to try it.
					@Suppress("DEPRECATION")
					Slider(
						value = paragraphPauseMs.toFloat(),
						onValueChange = { viewModel.ttsManager.setParagraphPause(it.roundToInt()) },
						valueRange = PAUSE_RANGE,
						steps = 0
					)
				}
				Spacer(modifier = Modifier.height(16.dp))
				SpeechDictionaryRow(
					modifier = Modifier.focusRequester(speechDictionaryFocus),
					onOpen = {
						openedSpeechDictionary = true
						onOpenSpeechDictionary()
					}
				)
				Spacer(modifier = Modifier.height(16.dp))
				Row(
					modifier = Modifier
						.fillMaxWidth()
						.toggleable(
							value = stopAfterFindMatch,
							onValueChange = { settings.stopAfterFindMatch.set(it) },
							role = Role.Switch
						).padding(vertical = 8.dp),
					verticalAlignment = Alignment.CenterVertically,
					horizontalArrangement = Arrangement.SpaceBetween
				) {
					Column(modifier = Modifier.weight(1f)) {
						// TRANSLATORS: Toggle controlling whether TTS stops after the paragraph containing a Find match while Find is the navigation unit
						Text(t("Stop reading after search matches"))
						// TRANSLATORS: Explanation of the Find playback setting; turning it off lets reading continue without changing the navigation unit
						Text(
							t("Turn off to continue reading while navigating by search matches."),
							style = MaterialTheme.typography.bodySmall,
							color = MaterialTheme.colorScheme.onSurfaceVariant
						)
					}
					Switch(checked = stopAfterFindMatch, onCheckedChange = null)
				}
				Spacer(modifier = Modifier.height(16.dp))
				Button(
					onClick = {
						// TRANSLATORS: Sentence spoken aloud to preview the selected speech engine, voice, rate and pitch
						viewModel.ttsManager.speak(t("This is a sample of the selected speech engine."), isSample = true)
					},
					modifier = Modifier.fillMaxWidth()
				) {
					// TRANSLATORS: Button to speak a sample sentence using the currently selected TTS voice/rate/pitch
					Text(t("Play Sample"))
				}
			}
		}
	}
}
