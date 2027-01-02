package dev.paperback.android.ui.components

import androidx.compose.ui.focus.FocusRequester
import kotlinx.coroutines.delay

/** A little longer than one screen takes to fade into another. */
private const val SCREEN_SETTLE_MS = 1_000L

/** Compose throws when focus is asked for before the node is placed, which a screen or dialog opening can race; focus then just stays where TalkBack put it. */
fun FocusRequester.requestFocusIfPlaced() {
	try {
		requestFocus()
	} catch (_: IllegalStateException) {
		// Not placed yet.
	}
}

/** TalkBack picks its own starting point as a screen opens, over any focus asked for sooner. */
suspend fun FocusRequester.requestFocusOnceSettled() {
	delay(SCREEN_SETTLE_MS)
	requestFocusIfPlaced()
}
