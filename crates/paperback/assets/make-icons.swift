// Draws Paperback's icon, an open book with an orange ribbon on the purple of the Android background, and writes
// every copy of it the apps, the stores and the website use.
//
//   swift crates/paperback/assets/make-icons.swift
//
// Run it from the repository root on a Mac. It needs cwebp for Android's older launcher icons (brew install webp).
// The shapes are drawn in a 512 by 512 square with y going down, the way the icon was first laid out.
import AppKit

let root = FileManager.default.currentDirectoryPath

func color(_ hex: UInt32) -> CGColor {
	CGColor(srgbRed: CGFloat(hex >> 16 & 0xff) / 255, green: CGFloat(hex >> 8 & 0xff) / 255, blue: CGFloat(hex & 0xff) / 255, alpha: 1)
}

// The background is the one in android/app/src/main/res/drawable/ic_launcher_background.xml, so the adaptive icon
// and every flat copy match.
let gradientStops: [(UInt32, CGFloat)] = [(0x453c60, 0), (0x564c7f, 0.25), (0x564a94, 0.5), (0x6559b6, 0.75), (0x7a6ddc, 1)]
let lavender = color(0xddd8f8)
let paper = color(0xfffeff)
let ribbon = color(0xffad5c)
let spine = color(0x5b4fa8)
let pageEdge = color(0xb9b1ea)
let cover = color(0x2e275c)

// The book, in 512 units: the spine runs from spineTop to spineBottom, and the pages reach outerX either side of it,
// rising to outerTop and outerBottom at their outer edges.
let spineTop: CGFloat = 196, spineBottom: CGFloat = 386
let outerTop: CGFloat = 146, outerBottom: CGFloat = 342, outerX: CGFloat = 168
/// Everything the book covers, ribbon included, for fitting it into Android's safe zone.
let bookBounds = CGRect(x: 256 - outerX - 14, y: 96, width: 2 * (outerX + 14), height: spineBottom + 22 - 96)

/// One page, curling steeply down into the spine and flattening toward its outer edge. `side` is -1 or 1.
func page(_ side: CGFloat, grow: CGFloat = 0, drop: CGFloat = 0, dropAtSpine: CGFloat = 0) -> CGPath {
	let path = CGMutablePath()
	let x = 256 + side * (outerX + grow)
	let top = outerTop + drop, bottom = outerBottom + dropAtSpine
	let spineTopY = spineTop + drop, spineBottomY = spineBottom + dropAtSpine
	path.move(to: CGPoint(x: 256, y: spineTopY))
	path.addCurve(to: CGPoint(x: x, y: top), control1: CGPoint(x: 256 + side * outerX * 0.1, y: top + 2), control2: CGPoint(x: 256 + side * outerX * 0.55, y: top - 4))
	path.addLine(to: CGPoint(x: x, y: bottom))
	path.addCurve(to: CGPoint(x: 256, y: spineBottomY), control1: CGPoint(x: 256 + side * outerX * 0.55, y: bottom - 4), control2: CGPoint(x: 256 + side * outerX * 0.1, y: bottom + 2))
	path.closeSubpath()
	return path
}

/// The ribbon standing up out of the top of the spine, with a notch cut in its end.
func ribbonPath() -> CGPath {
	let path = CGMutablePath()
	let top: CGFloat = 96, bottom: CGFloat = 220, half: CGFloat = 28
	path.move(to: CGPoint(x: 256 - half, y: top))
	path.addLine(to: CGPoint(x: 256, y: top + half * 1.1))
	path.addLine(to: CGPoint(x: 256 + half, y: top))
	path.addLine(to: CGPoint(x: 256 + half, y: bottom))
	path.addLine(to: CGPoint(x: 256 - half, y: bottom))
	path.closeSubpath()
	return path
}

func fill(_ ctx: CGContext, _ path: CGPath, _ fillColor: CGColor) {
	ctx.addPath(path)
	ctx.setFillColor(fillColor)
	ctx.fillPath()
}

/// Draws the book in 512 units; the caller has already set up the transform.
func drawBook(_ ctx: CGContext) {
	fill(ctx, ribbonPath(), ribbon)
	// The cover, then the edges of the pages beneath, showing below the open pages.
	for side in [CGFloat(-1), 1] {
		fill(ctx, page(side, grow: 14, drop: 14, dropAtSpine: 22), cover)
	}
	for side in [CGFloat(-1), 1] {
		fill(ctx, page(side, grow: 4, drop: 8, dropAtSpine: 10), pageEdge)
	}
	fill(ctx, page(-1), lavender)
	fill(ctx, page(1), paper)
	ctx.setStrokeColor(spine)
	ctx.setLineWidth(8)
	ctx.move(to: CGPoint(x: 256, y: spineTop + 2))
	ctx.addLine(to: CGPoint(x: 256, y: spineBottom - 2))
	ctx.strokePath()
}

func drawBackground(_ ctx: CGContext, width: CGFloat, height: CGFloat) {
	let gradient = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB), colors: gradientStops.map { color($0.0) } as CFArray, locations: gradientStops.map(\.1))!
	ctx.drawLinearGradient(gradient, start: .zero, end: CGPoint(x: width, y: height), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
}

/// A canvas with y going down, as the shapes are written.
/// An opaque canvas has no alpha channel at all, which the App Store requires of the 1024 icon.
func canvas(width: Int, height: Int, opaque: Bool, _ draw: (CGContext) -> Void) -> NSBitmapImageRep {
	let alpha: CGImageAlphaInfo = opaque ? .noneSkipLast : .premultipliedLast
	let ctx = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: alpha.rawValue)!
	ctx.setShouldAntialias(true)
	ctx.translateBy(x: 0, y: CGFloat(height))
	ctx.scaleBy(x: 1, y: -1)
	draw(ctx)
	return NSBitmapImageRep(cgImage: ctx.makeImage()!)
}

/// The whole icon: the book on its background, filling the square, as iOS, macOS and the stores want it.
func fullIcon(_ size: Int) -> NSBitmapImageRep {
	canvas(width: size, height: size, opaque: true) { ctx in
		let s = CGFloat(size)
		drawBackground(ctx, width: s, height: s)
		ctx.scaleBy(x: s / 512, y: s / 512)
		drawBook(ctx)
	}
}

/// The book alone on a transparent square, for Android's adaptive icon. Launchers crop the 108dp square to as little
/// as a 66dp circle, so the book is fitted inside that circle.
func foreground(_ size: Int) -> NSBitmapImageRep {
	canvas(width: size, height: size, opaque: false) { ctx in
		let s = CGFloat(size)
		let diagonal = hypot(bookBounds.width, bookBounds.height)
		let scale = s * (66 / 108) / diagonal
		ctx.translateBy(x: s / 2, y: s / 2)
		ctx.scaleBy(x: scale, y: scale)
		ctx.translateBy(x: -bookBounds.midX, y: -bookBounds.midY)
		drawBook(ctx)
	}
}

/// The full icon cut to a circle, for launchers older than adaptive icons that ask for a round one.
func roundIcon(_ size: Int) -> NSBitmapImageRep {
	canvas(width: size, height: size, opaque: false) { ctx in
		let s = CGFloat(size)
		ctx.addEllipse(in: CGRect(x: 0, y: 0, width: s, height: s))
		ctx.clip()
		drawBackground(ctx, width: s, height: s)
		ctx.scaleBy(x: s / 512, y: s / 512)
		drawBook(ctx)
	}
}

/// Google Play's 1024 by 500 feature graphic: the book, the name, and what it is.
func featureGraphic() -> NSBitmapImageRep {
	canvas(width: 1024, height: 500, opaque: true) { ctx in
		drawBackground(ctx, width: 1024, height: 500)
		ctx.saveGState()
		ctx.translateBy(x: 40, y: 30)
		ctx.scaleBy(x: 440 / 512, y: 440 / 512)
		drawBook(ctx)
		ctx.restoreGState()
		// Text draws upside down in a flipped context unless AppKit is told the context is flipped.
		let flipped = NSGraphicsContext(cgContext: ctx, flipped: true)
		NSGraphicsContext.current = flipped
		let title = NSAttributedString(string: "Paperback", attributes: [.font: NSFont.systemFont(ofSize: 92, weight: .bold), .foregroundColor: NSColor.white])
		title.draw(at: NSPoint(x: 490, y: 170))
		let tagline = NSAttributedString(string: "Fast, accessible ebook & document reader", attributes: [.font: NSFont.systemFont(ofSize: 26, weight: .regular), .foregroundColor: NSColor(cgColor: lavender)!])
		tagline.draw(at: NSPoint(x: 494, y: 290))
	}
}

func png(_ rep: NSBitmapImageRep) -> Data { rep.representation(using: .png, properties: [:])! }

func write(_ data: Data, _ path: String) {
	let url = URL(fileURLWithPath: root).appendingPathComponent(path)
	try! FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
	try! data.write(to: url)
	print("wrote \(path)")
}

func webp(_ rep: NSBitmapImageRep, _ path: String) {
	let temp = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString + ".png")
	try! png(rep).write(to: temp)
	let process = Process()
	process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
	process.arguments = ["cwebp", "-quiet", "-lossless", temp.path, "-o", URL(fileURLWithPath: root).appendingPathComponent(path).path]
	try! process.run()
	process.waitUntilExit()
	precondition(process.terminationStatus == 0, "cwebp failed for \(path); is it installed?")
	try? FileManager.default.removeItem(at: temp)
	print("wrote \(path)")
}

/// A Windows icon. Sizes up to 48 are stored as bitmaps, which every part of Windows reads; larger ones as PNG.
func ico(_ sizes: [Int]) -> Data {
	var entries: [(Int, Data)] = []
	for size in sizes {
		let rep = fullIcon(size)
		if size > 48 {
			entries.append((size, png(rep)))
			continue
		}
		// A 32-bit bitmap: the header says twice the height, for the AND mask that follows the pixels.
		var dib = Data()
		func u32(_ v: UInt32) { withUnsafeBytes(of: v.littleEndian) { dib.append(contentsOf: $0) } }
		func u16(_ v: UInt16) { withUnsafeBytes(of: v.littleEndian) { dib.append(contentsOf: $0) } }
		u32(40); u32(UInt32(size)); u32(UInt32(size * 2)); u16(1); u16(32); u32(0); u32(UInt32(size * size * 4)); u32(0); u32(0); u32(0); u32(0)
		for y in (0..<size).reversed() {
			for x in 0..<size {
				let c = rep.colorAt(x: x, y: y)!.usingColorSpace(.sRGB)!
				dib.append(contentsOf: [c.blueComponent, c.greenComponent, c.redComponent, c.alphaComponent].map { UInt8(($0 * 255).rounded()) })
			}
		}
		let maskRow = (size + 31) / 32 * 4
		dib.append(Data(count: maskRow * size))
		entries.append((size, dib))
	}
	var out = Data()
	func u16(_ v: UInt16) { withUnsafeBytes(of: v.littleEndian) { out.append(contentsOf: $0) } }
	func u32(_ v: UInt32) { withUnsafeBytes(of: v.littleEndian) { out.append(contentsOf: $0) } }
	u16(0); u16(1); u16(UInt16(entries.count))
	var offset = 6 + 16 * entries.count
	for (size, data) in entries {
		out.append(UInt8(size >= 256 ? 0 : size)); out.append(UInt8(size >= 256 ? 0 : size)); out.append(0); out.append(0)
		u16(1); u16(32); u32(UInt32(data.count)); u32(UInt32(offset))
		offset += data.count
	}
	for (_, data) in entries { out.append(data) }
	return out
}

func icns(_ path: String) {
	let set = FileManager.default.temporaryDirectory.appendingPathComponent("paperback-\(UUID().uuidString).iconset")
	try! FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
	for base in [16, 32, 128, 256, 512] {
		try! png(fullIcon(base)).write(to: set.appendingPathComponent("icon_\(base)x\(base).png"))
		try! png(fullIcon(base * 2)).write(to: set.appendingPathComponent("icon_\(base)x\(base)@2x.png"))
	}
	let process = Process()
	process.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
	process.arguments = ["-c", "icns", set.path, "-o", URL(fileURLWithPath: root).appendingPathComponent(path).path]
	try! process.run()
	process.waitUntilExit()
	precondition(process.terminationStatus == 0, "iconutil failed")
	try? FileManager.default.removeItem(at: set)
	print("wrote \(path)")
}

// Desktop.
write(png(fullIcon(512)), "crates/paperback/assets/paperback.png")
write(ico([16, 20, 24, 32, 40, 48, 64, 128, 256]), "crates/paperback/assets/paperback.ico")
icns("crates/paperback/assets/paperback.icns")
// iOS.
for size in [120, 152, 1024] {
	write(png(fullIcon(size)), "ios/Paperback/Assets.xcassets/AppIcon.appiconset/Icon-\(size).png")
}
// Android: the adaptive icon's foreground at each density, and the older square and round icons.
for (density, scale) in [("mdpi", 1), ("hdpi", 1.5), ("xhdpi", 2), ("xxhdpi", 3), ("xxxhdpi", 4)] as [(String, Double)] {
	write(png(foreground(Int(108 * scale))), "android/app/src/main/res/drawable-\(density)/ic_launcher_foreground.png")
	webp(fullIcon(Int(48 * scale)), "android/app/src/main/res/mipmap-\(density)/ic_launcher.webp")
	webp(roundIcon(Int(48 * scale)), "android/app/src/main/res/mipmap-\(density)/ic_launcher_round.webp")
}
write(png(fullIcon(512)), "android/store_assets/app_icon_512.png")
write(png(featureGraphic()), "android/store_assets/feature_graphic_1024x500.png")
// The website's favicon and link preview.
write(png(fullIcon(512)), "web/images/icon-512.png")
