//! The phones set the core's language for the whole process, so this runs as its own test binary, where no other test expects English.
use paperback_core::set_core_language;

#[test]
fn the_core_speaks_the_language_the_app_chose() {
	set_core_language("hu".to_string());
	assert_eq!(patois::t("Image"), "Kép");
	set_core_language("pt-BR".to_string());
	assert_eq!(patois::t("Image"), "Imagem", "a region's catalog is found whatever its case and separator");
	set_core_language("en".to_string());
	assert_eq!(patois::t("Image"), "Image");
}
