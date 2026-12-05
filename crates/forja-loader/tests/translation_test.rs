use forja_loader::PoCatalog;

#[test]
fn parses_entries_with_continuations_and_escapes() {
    let catalog = PoCatalog::parse(
        r#"
msgid ""
msgstr ""
"Language: es\n"

#. field string
msgid "Contact"
msgstr "Contacto"

msgid "Archived contacts "
"are hidden"
msgstr "Los contactos archivados "
"se ocultan"

msgid "Say \"hi\""
msgstr "Di \"hola\""

msgid "Untranslated"
msgstr ""
"#,
    );
    assert_eq!(catalog.get("Contact").map(String::as_str), Some("Contacto"));
    assert_eq!(
        catalog
            .get("Archived contacts are hidden")
            .map(String::as_str),
        Some("Los contactos archivados se ocultan")
    );
    assert_eq!(
        catalog.get("Say \"hi\"").map(String::as_str),
        Some("Di \"hola\"")
    );
    assert!(!catalog.contains_key("Untranslated") && !catalog.contains_key(""));
}
