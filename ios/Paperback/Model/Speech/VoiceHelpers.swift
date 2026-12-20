import AVFoundation

struct VoiceSection: Identifiable {
	var id: String { language }
	let language: String
	let items: [VoiceItem]
}

struct VoiceItem: Identifiable {
	let id: String
	let label: String
	let identifier: String
}

func voiceBaseName(_ voice: AVSpeechSynthesisVoice) -> String {
	voiceBaseName(ofName: voice.name)
}

/// Lets the picker group one voice's qualities; only the last bracket is a quality, so "Alice (US)" keeps its own.
func voiceBaseName(ofName name: String) -> String {
	guard name.hasSuffix(")"), let range = name.range(of: " (", options: .backwards) else {
		return name
	}
	return String(name[..<range.lowerBound])
}

func qualityLabel(_ voice: AVSpeechSynthesisVoice) -> String {
	switch voice.quality {
	case .enhanced: return "Enhanced"
	case .premium: return "Premium"
	default: return "Standard"
	}
}

/// Quality tells Apple's own voices of one family apart, but an app such as Classic Voices adds voices of one quality named with a bracket ("Samantha (iOS 3)"), which `voiceBaseName` takes for a quality, so a family with two voices of one quality shows their full names (#1508).
func familyLabels(baseName: String, names: [String], qualities: [String]) -> [String] {
	if names.count == 1 { return [baseName] }
	if Set(qualities).count == qualities.count { return qualities.map { "\(baseName) — \($0)" } }
	return zip(names, qualities).map { name, quality in
		names.filter { $0 == name }.count > 1 ? "\(name) — \(quality)" : name
	}
}

func languageLabel(_ code: String) -> String {
	Locale.current.localizedString(forIdentifier: code) ?? code
}

extension VoiceFilter {
	var label: String {
		switch self {
		case .all:
			return "All voices"
		case .language(let lang):
			let name = Locale.current.localizedString(forIdentifier: lang) ?? lang
			return "All \(name) voices"
		case .voices(let ids):
			if ids.isEmpty { return "No voices selected" }
			if ids.count == 1, let v = AVSpeechSynthesisVoice(identifier: ids[0]) { return v.name }
			return "\(ids.count) voices"
		}
	}
}

func buildSections(from voices: [AVSpeechSynthesisVoice]) -> [VoiceSection] {
	let nativeCode = Locale.current.language.languageCode?.identifier ?? ""

	var byLang: [String: [String: [AVSpeechSynthesisVoice]]] = [:]
	for voice in voices {
		byLang[voice.language, default: [:]][voiceBaseName(voice), default: []].append(voice)
	}

	return byLang.map { lang, families -> VoiceSection in
		let items =
			families
			.sorted { $0.key < $1.key }
			.flatMap { baseName, voices -> [VoiceItem] in
				let sorted = voices.sorted { ($0.quality.rawValue, $0.name) < ($1.quality.rawValue, $1.name) }
				let labels = familyLabels(
					baseName: baseName, names: sorted.map(\.name), qualities: sorted.map(qualityLabel))
				return zip(sorted, labels).map { v, label in
					VoiceItem(id: v.identifier, label: label, identifier: v.identifier)
				}
			}
		return VoiceSection(language: lang, items: items)
	}
	.sorted { a, b in
		let aCode = a.language.components(separatedBy: "-").first ?? ""
		let bCode = b.language.components(separatedBy: "-").first ?? ""
		let aNative = aCode == nativeCode
		let bNative = bCode == nativeCode
		if aNative != bNative { return aNative }
		return a.language < b.language
	}
}
