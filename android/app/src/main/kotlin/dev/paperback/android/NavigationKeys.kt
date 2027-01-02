package dev.paperback.android

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable data object Main : NavKey

@Serializable data object SettingsRoute : NavKey

@Serializable data object TocRoute : NavKey

@Serializable data object AllDocumentsRoute : NavKey

@Serializable data object ElementsRoute : NavKey

@Serializable data object BookmarksRoute : NavKey

@Serializable data object VersionsRoute : NavKey

@Serializable data object BrailleExportRoute : NavKey

@Serializable data object BrailleCodesRoute : NavKey

@Serializable data object SpeechDictionaryRoute : NavKey
