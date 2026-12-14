import AVFoundation
import XCTest

@testable import Paperback

@MainActor
final class SynthesisTrackerTests: XCTestCase {
	private let sentences =
		"The old house stood at the end of the lane, where the trees leaned close and the light came late. Nobody had lived there for years, though people still spoke of the family who built it. "

	/// iOS 27.2 writes a long paragraph in parts, with an empty buffer after each one.
	func testALongParagraphIsWrittenToItsEnd() async throws {
		let short = try await seconds(of: sentences)
		let long = try await seconds(of: String(repeating: sentences, count: 6))
		XCTAssertGreaterThan(short, 1)
		XCTAssertGreaterThan(long, short * 5)
	}

	/// The length of the audio that the tracker hands over for `text`.
	private func seconds(of text: String) async throws -> Double {
		let tracker = SynthesisTracker()
		let synthesizer = AVSpeechSynthesizer()
		synthesizer.delegate = tracker
		let utterance = AVSpeechUtterance(string: text)
		utterance.voice = AVSpeechSynthesisVoice(language: "en-US")
		var seconds: Double?
		let written = expectation(description: "The paragraph is written")
		tracker.write(utterance, on: synthesizer) { buffers in
			seconds = buffers.reduce(0) { $0 + Double($1.frameLength) / $1.format.sampleRate }
			written.fulfill()
		}
		// The simulator's speech service sometimes never answers.
		await fulfillment(of: [written], timeout: 60)
		tracker.stop(synthesizer)
		return try XCTUnwrap(seconds)
	}
}
