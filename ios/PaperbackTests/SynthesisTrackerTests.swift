import AVFoundation
import XCTest

@testable import Paperback

@MainActor
final class SynthesisTrackerTests: XCTestCase {
	private let sentences =
		"The old house stood at the end of the lane, where the trees leaned close and the light came late. Nobody had lived there for years, though people still spoke of the family who built it. "

	/// iOS 27.2 writes a long paragraph in parts, with an empty buffer after each one.
	func testALongParagraphIsWrittenToItsEnd() async {
		let short = await seconds(of: sentences)
		let long = await seconds(of: String(repeating: sentences, count: 6))
		XCTAssertGreaterThan(short, 1)
		XCTAssertGreaterThan(long, short * 5)
	}

	/// The length of the audio that the tracker hands over for `text`.
	private func seconds(of text: String) async -> Double {
		let tracker = SynthesisTracker()
		let synthesizer = AVSpeechSynthesizer()
		synthesizer.delegate = tracker
		let utterance = AVSpeechUtterance(string: text)
		utterance.voice = AVSpeechSynthesisVoice(language: "en-US")
		return await withCheckedContinuation { continuation in
			tracker.write(utterance, on: synthesizer) { buffers in
				// Held until here, since the tracker and the delegate only keep weak references.
				withExtendedLifetime((tracker, synthesizer)) {
					continuation.resume(
						returning: buffers.reduce(0) { $0 + Double($1.frameLength) / $1.format.sampleRate })
				}
			}
		}
	}
}
