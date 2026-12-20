package dev.paperback.android.ui.components

import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.paperback.ReadingLayout
import uniffi.paperback.ReadingUnitKind

/** Icons and spacers smaller than this are decoration, as on iOS, and would only interrupt the text. */
private const val MIN_PICTURE_PX = 24

private const val CACHE_BYTES = 32 * 1024 * 1024

private const val BYTES_PER_PIXEL = 4

/** A picture is looked up once, and so is the lack of one: most lines have none. */
private class PictureSlot(val bitmap: ImageBitmap?)

/** The pictures Read draws above their placeholders, read from the book and decoded off the main thread, keeping those near the reader. */
class ReadingPictures(private val layout: ReadingLayout, private val maxWidthPx: Int) {
	private val cache = object : LruCache<Long, PictureSlot>(CACHE_BYTES) {
		override fun sizeOf(key: Long, value: PictureSlot): Int =
			value.bitmap?.let { it.width * it.height * BYTES_PER_PIXEL } ?: 1
	}

	/** Null both when it isn't loaded yet and when there is none; [load] tells the two apart. */
	fun cached(position: Long): ImageBitmap? = cache[position]?.bitmap

	suspend fun load(position: Long): ImageBitmap? {
		cache[position]?.let { return it.bitmap }
		val bitmap = withContext(Dispatchers.IO) { decode(position) }
		cache.put(position, PictureSlot(bitmap))
		return bitmap
	}

	/** Only a unit that is a picture and nothing else, as on iOS: a linked picture stays the link a reader can follow. */
	private fun decode(position: Long): ImageBitmap? {
		val unit = layout.unitAtPosition(position)
		val info = layout.units(unit, 1).firstOrNull() ?: return null
		if (info.kind != ReadingUnitKind.IMAGE || info.links.isNotEmpty()) return null
		val bytes = layout.picture(unit)
		if (bytes.isEmpty()) return null
		val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
		BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
		if (bounds.outWidth < MIN_PICTURE_PX || bounds.outHeight < MIN_PICTURE_PX) return null
		// Halved until it fits the screen's width, so a scan of a few thousand pixels doesn't take tens of megabytes to show at phone size.
		var sample = 1
		while (bounds.outWidth / (sample * 2) >= maxWidthPx) sample *= 2
		val options = BitmapFactory.Options().apply { inSampleSize = sample }
		return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)?.asImageBitmap()
	}
}
