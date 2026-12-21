//! Line drawings are often dark ink on a transparent ground, as Standard Ebooks marks theirs. On a dark page that ink all but vanishes, or a reader draws the picture on a white box to keep it, so such a picture is drawn with light ink instead, as Standard Ebooks' own reading system does.

use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};

/// Every seventh pixel is enough to tell, and keeps this quick for a large picture.
const SAMPLE_STEP: usize = 7;

/// Whether `rgba` is dark ink on a transparent ground: at least a tenth clear, gray all but everywhere it isn't, and mostly dark there. A photo or a coloured picture is left as it is, since inverting it would be wrong.
#[must_use]
pub fn is_ink_on_transparent(rgba: &[u8]) -> bool {
	let (mut clear, mut opaque, mut coloured, mut dark) = (0usize, 0usize, 0usize, 0usize);
	for &[r, g, b, a] in rgba.as_chunks::<4>().0.iter().step_by(SAMPLE_STEP) {
		if a < 128 {
			clear += 1;
			continue;
		}
		opaque += 1;
		if r.abs_diff(g) > 24 || g.abs_diff(b) > 24 || r.abs_diff(b) > 24 {
			coloured += 1;
		}
		if u32::from(r) + u32::from(g) + u32::from(b) < 3 * 128 {
			dark += 1;
		}
	}
	let total = clear + opaque;
	opaque > 0 && clear * 10 >= total && coloured * 50 <= opaque && dark * 2 > opaque
}

/// Turns dark ink light and light ink dark, keeping the transparency, the way Standard Ebooks inverts these pictures in dark mode.
pub fn lighten_ink(rgba: &mut [u8]) {
	for pixel in rgba.as_chunks_mut::<4>().0 {
		for channel in &mut pixel[..3] {
			*channel = 255 - *channel;
		}
	}
}

/// The picture to draw on a dark page, as PNG, when `bytes` is dark ink on a transparent ground; `None` for any other picture, which is drawn as it is.
#[must_use]
pub fn lightened_for_dark_page(bytes: &[u8]) -> Option<Vec<u8>> {
	let mut rgba = image::load_from_memory(bytes).ok()?.into_rgba8();
	if !is_ink_on_transparent(&rgba) {
		return None;
	}
	lighten_ink(&mut rgba);
	let mut png = Vec::new();
	PngEncoder::new(&mut png).write_image(&rgba, rgba.width(), rgba.height(), ExtendedColorType::Rgba8).ok()?;
	Some(png)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A square of `side` pixels with a diagonal stroke of `ink` across a ground of `ground`.
	fn drawing(side: usize, ink: [u8; 4], ground: [u8; 4]) -> Vec<u8> {
		(0..side * side)
			.flat_map(|i| if i % side == i / side || i % side == (i / side + 1) % side { ink } else { ground })
			.collect()
	}

	#[test]
	fn black_ink_on_a_clear_ground_is_ink() {
		assert!(is_ink_on_transparent(&drawing(64, [0, 0, 0, 255], [0, 0, 0, 0])));
		assert!(is_ink_on_transparent(&drawing(64, [40, 40, 40, 255], [255, 255, 255, 0])));
	}

	#[test]
	fn a_photo_a_coloured_drawing_and_light_ink_are_left_alone() {
		assert!(!is_ink_on_transparent(&drawing(64, [0, 0, 0, 255], [255, 255, 255, 255])));
		assert!(!is_ink_on_transparent(&drawing(64, [200, 30, 30, 255], [0, 0, 0, 0])));
		assert!(!is_ink_on_transparent(&drawing(64, [250, 250, 250, 255], [0, 0, 0, 0])));
		assert!(!is_ink_on_transparent(&[]));
	}

	#[test]
	fn lightening_inverts_the_ink_and_keeps_the_transparency() {
		let mut rgba = vec![0, 0, 0, 255, 255, 255, 255, 0, 30, 60, 90, 128];
		lighten_ink(&mut rgba);
		assert_eq!(rgba, vec![255, 255, 255, 255, 0, 0, 0, 0, 225, 195, 165, 128]);
	}

	#[test]
	fn a_drawing_comes_back_lightened_and_a_photo_does_not() {
		let encode = |rgba: &[u8]| {
			let mut png = Vec::new();
			PngEncoder::new(&mut png).write_image(rgba, 64, 64, ExtendedColorType::Rgba8).unwrap();
			png
		};
		let lightened = lightened_for_dark_page(&encode(&drawing(64, [0, 0, 0, 255], [0, 0, 0, 0]))).unwrap();
		let pixel = image::load_from_memory(&lightened).unwrap().into_rgba8().get_pixel(0, 0).0;
		assert_eq!(pixel, [255, 255, 255, 255]);
		assert_eq!(lightened_for_dark_page(&encode(&drawing(64, [0, 0, 0, 255], [255, 255, 255, 255]))), None);
	}
}
