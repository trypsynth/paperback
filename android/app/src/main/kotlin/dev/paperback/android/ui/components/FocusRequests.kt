package dev.paperback.android.ui.components

import androidx.compose.ui.focus.FocusRequester

/** Compose throws when focus is asked for before the node is placed, which a screen or dialog opening can race; focus then just stays where TalkBack put it. */
fun FocusRequester.requestFocusIfPlaced() {
	try {
		requestFocus()
	} catch (_: IllegalStateException) {
		// Not placed yet.
	}
}
