package dev.paperback.android.ui.state

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.util.Locale
import kotlin.time.Duration.Companion.seconds

private const val SECONDS_PER_MINUTE = 60

/** Minutes keep counting past an hour, since the timer is set in minutes. Digits follow the device's locale, read here rather than in a composable, where lint wants it read observably. */
fun formatCountdown(totalSeconds: Int): String =
	String.format(Locale.getDefault(), "%d:%02d", totalSeconds / SECONDS_PER_MINUTE, totalSeconds % SECONDS_PER_MINUTE)

/** [onExpired] runs before [expired] is emitted, so a listener (an announcement, say) can count on playback already being stopped. */
class SleepTimer(private val scope: CoroutineScope, private val onExpired: () -> Unit) {
	private val _remaining = MutableStateFlow<Int?>(null)

	val remaining: StateFlow<Int?> = _remaining.asStateFlow()

	private val _expired = MutableSharedFlow<Unit>(extraBufferCapacity = 1)

	val expired: SharedFlow<Unit> = _expired.asSharedFlow()

	private var job: Job? = null

	fun start(minutes: Int) {
		job?.cancel()
		job = scope.launch {
			var secondsLeft = minutes * SECONDS_PER_MINUTE
			_remaining.value = secondsLeft
			while (secondsLeft > 0) {
				delay(1.seconds)
				secondsLeft--
				_remaining.value = secondsLeft
			}
			_remaining.value = null
			onExpired()
			_expired.emit(Unit)
		}
	}

	fun cancel() {
		job?.cancel()
		job = null
		_remaining.value = null
	}
}
