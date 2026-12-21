import XCTest

@testable import Paperback

final class VoiceLabelTests: XCTestCase {
	func testALoneVoiceIsItsName() {
		XCTAssertEqual(["Samantha"], familyLabels(baseName: "Samantha", names: ["Samantha"], qualities: ["Standard"]))
	}

	func testAppleQualitiesOfOneVoiceAreToldApartByQuality() {
		let labels = familyLabels(
			baseName: "Samantha", names: ["Samantha", "Samantha (Enhanced)"], qualities: ["Standard", "Enhanced"])
		XCTAssertEqual(["Samantha — Standard", "Samantha — Enhanced"], labels)
	}

	/// Classic Voices' Samanthas are all standard, like the built-in one, so only their full names tell them apart (#1508).
	func testVoicesOfOneQualityAreToldApartByTheirFullNames() {
		let names = ["Samantha", "Samantha (iOS 3)", "Samantha (iOS 4)", "Samantha (iOS 5)", "Samantha (iOS 6)"]
		let labels = familyLabels(baseName: "Samantha", names: names, qualities: Array(repeating: "Standard", count: 5))
		XCTAssertEqual(names, labels)
	}

	func testVoicesWithOneNameAndQualityStillShowTheirQualityBesideOthers() {
		let labels = familyLabels(
			baseName: "Samantha", names: ["Samantha", "Samantha (iOS 3)", "Samantha (Enhanced)"],
			qualities: ["Standard", "Standard", "Enhanced"])
		XCTAssertEqual(["Samantha", "Samantha (iOS 3)", "Samantha (Enhanced)"], labels)
	}
}
