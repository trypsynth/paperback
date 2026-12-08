//! Adobe, Apple and Readium LCP lock an EPUB the same way: its chapters are encrypted, and `META-INF/encryption.xml` names each encrypted file and how. Fonts are listed there too when they are obfuscated so they can't be lifted out of the book, which leaves the text readable, so only an encrypted chapter means the book is locked.

use std::io::{Read, Seek};

use roxmltree::Document as XmlDocument;
use zip::ZipArchive;

use crate::util::zip::read_zip_entry_by_name;

/// The IDPF's and Adobe's font obfuscation, which isn't DRM.
const FONT_OBFUSCATION: [&str; 2] = ["http://www.idpf.org/2008/embedding", "http://ns.adobe.com/pdf/enc#RC"];

pub(super) fn chapters_are_encrypted<R: Read + Seek>(archive: &mut ZipArchive<R>) -> bool {
	let Ok(xml) = read_zip_entry_by_name(archive, "META-INF/encryption.xml") else {
		return false;
	};
	let Ok(document) = XmlDocument::parse(&xml) else {
		return false;
	};
	document.descendants().filter(|node| node.tag_name().name() == "EncryptedData").any(|data| {
		let attribute = |element: &str, name: &str| {
			data.descendants().find(|node| node.tag_name().name() == element).and_then(|node| node.attribute(name))
		};
		let algorithm = attribute("EncryptionMethod", "Algorithm").unwrap_or_default();
		let file = attribute("CipherReference", "URI").unwrap_or_default().to_ascii_lowercase();
		!FONT_OBFUSCATION.contains(&algorithm) && [".xhtml", ".html", ".htm"].iter().any(|end| file.ends_with(end))
	})
}

#[cfg(test)]
mod tests {
	use std::io::{Cursor, Write};

	use zip::{ZipWriter, write::SimpleFileOptions};

	use super::*;

	fn archive(encryption: Option<&str>) -> ZipArchive<Cursor<Vec<u8>>> {
		let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
		writer.start_file("mimetype", SimpleFileOptions::default()).unwrap();
		writer.write_all(b"application/epub+zip").unwrap();
		if let Some(encryption) = encryption {
			writer.start_file("META-INF/encryption.xml", SimpleFileOptions::default()).unwrap();
			writer.write_all(encryption.as_bytes()).unwrap();
		}
		ZipArchive::new(writer.finish().unwrap()).unwrap()
	}

	fn encrypted(algorithm: &str, file: &str) -> String {
		format!(
			r#"<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#"><enc:EncryptedData><enc:EncryptionMethod Algorithm="{algorithm}"/><enc:CipherData><enc:CipherReference URI="{file}"/></enc:CipherData></enc:EncryptedData></encryption>"#
		)
	}

	#[test]
	fn a_book_with_encrypted_chapters_is_locked() {
		// as Adobe's DRM, which libraries lend books with, encrypts them
		let adobe = encrypted("http://www.w3.org/2001/04/xmlenc#aes128-cbc", "OEBPS/Text/chapter01.xhtml");
		assert!(chapters_are_encrypted(&mut archive(Some(&adobe))));
	}

	#[test]
	fn obfuscated_fonts_or_no_encryption_leave_a_book_readable() {
		assert!(!chapters_are_encrypted(&mut archive(None)));
		let fonts = encrypted("http://www.idpf.org/2008/embedding", "OEBPS/Fonts/serif.otf");
		assert!(!chapters_are_encrypted(&mut archive(Some(&fonts))));
		// a font encrypted with real encryption still leaves the chapters to read
		let font = encrypted("http://www.w3.org/2001/04/xmlenc#aes128-cbc", "OEBPS/Fonts/serif.otf");
		assert!(!chapters_are_encrypted(&mut archive(Some(&font))));
	}
}
