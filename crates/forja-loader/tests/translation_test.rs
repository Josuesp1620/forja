use std::path::Path;

use forja_loader::{
    DeclarativeModule, PoEntry, PoFile, PoReader, PoReference, PoWriter, TranslationFileChain,
};
use forja_orm::{Module, ModuleTranslationFile};

const SPANISH: &str = r#"# Translation of Forja.
# This file contains the translation of the following modules:
#	* base
#
msgid ""
msgstr ""
"Project-Id-Version: Forja\n"
"Language: es\n"
"Content-Type: text/plain; charset=UTF-8\n"

#. module: base
#: model:ir.model.fields,field_description:base.field_res_partner__city
#: model:ir.model.fields,field_description:base.field_res_users__city
#: model_terms:ir.ui.view,arch_db:base.view_partner_form
msgid "City"
msgstr "Ciudad"

#. module: base
#. odoo-python
#: code:crates/forja-server/src/serialization/value_labeler.rs:0
msgid "Archived contacts "
"are hidden"
msgstr "Los contactos archivados "
"se ocultan"
#. modules: base, l10n_pe
#, python-format
#: model:res.country,name:base.pe selection:res.partner,type
msgctxt "country"
msgid "Say \"hi\"\n"
"to Peru"
msgstr "Di \"hola\"\n"
"al Perú"

#. module: base
#~ msgid "Gone"
#~ msgstr "Ido"

#. module: base
#: model:ir.ui.menu,name:base.menu_contacts
msgid "Untranslated"
msgstr ""
"#;

#[test]
fn reads_odoo_entries_with_comments_references_and_escapes() {
    let file = PoReader::read("base/i18n/es.po", SPANISH).unwrap();
    assert_eq!(file.metadata_value("Language"), Some("es"));
    assert_eq!(file.header_comments[0], "Translation of Forja.");
    assert_eq!(file.entries.len(), 4, "the obsolete entry is skipped");

    let city = &file.entries[0];
    assert_eq!(
        (city.source.as_str(), city.translation.as_str()),
        ("City", "Ciudad")
    );
    assert_eq!(city.modules, ["base"]);
    assert_eq!(
        city.references,
        [
            PoReference::model(
                "ir.model.fields",
                "field_description",
                "base.field_res_partner__city"
            ),
            PoReference::model(
                "ir.model.fields",
                "field_description",
                "base.field_res_users__city"
            ),
            PoReference::model_terms("ir.ui.view", "arch_db", "base.view_partner_form"),
        ]
    );

    let archived = &file.entries[1];
    assert_eq!(archived.source, "Archived contacts are hidden");
    assert_eq!(archived.translation, "Los contactos archivados se ocultan");
    assert!(archived.has_comment(PoEntry::SERVER_CODE_COMMENT));
    assert_eq!(
        archived.references,
        [PoReference::code(
            "crates/forja-server/src/serialization/value_labeler.rs"
        )]
    );

    let greeting = &file.entries[2];
    assert_eq!(greeting.modules, ["base", "l10n_pe"]);
    assert_eq!(greeting.context.as_deref(), Some("country"));
    assert_eq!(greeting.source, "Say \"hi\"\nto Peru");
    assert_eq!(greeting.translation, "Di \"hola\"\nal Perú");
    assert_eq!(greeting.flags, ["python-format"]);
    assert_eq!(
        greeting.references,
        [PoReference::model("res.country", "name", "base.pe")],
        "deprecated `selection:` references are ignored"
    );
    assert!(!file.entries[3].is_translated());
}

#[test]
fn refuses_malformed_files_with_their_line() {
    let error = PoReader::read("x.po", "msgid \"a\"\nmsgstr \"b\nfoo").unwrap_err();
    assert!(error.to_string().starts_with("x.po:2:"), "{error}");
    assert!(PoReader::read("x.po", "msgid \"a\"\nmsgstr[0] \"b\"").is_err());
}

#[test]
fn writes_what_it_reads() {
    let file = PoReader::read("base/i18n/es.po", SPANISH).unwrap();
    let written = PoWriter::write(&file);
    assert!(written.contains(
        "#. module: base\n#: model:ir.model.fields,field_description:base.field_res_partner__city\n"
    ));
    assert!(
        written.contains("#. modules: base, l10n_pe\n#: model:res.country,name:base.pe\n"),
        "{written}"
    );
    assert!(written.contains("#: code:crates/forja-server/src/serialization/value_labeler.rs:0\n"));
    assert!(
        written.contains("msgctxt \"country\"\nmsgid \"\"\n\"Say \\\"hi\\\"\\n\"\n\"to Peru\"\n")
    );
    assert_eq!(PoReader::read("again.po", &written).unwrap(), file);
}

#[test]
fn wraps_long_strings_without_breaking_words() {
    let long = "Display format to use for addresses belonging to this country, with %(street)s and %(city)s";
    let file = PoFile {
        entries: vec![PoEntry::new(long, "")],
        ..PoFile::default()
    };
    let written = PoWriter::write(&file);
    let lines: Vec<&str> = written
        .lines()
        .skip_while(|line| *line != "msgid \"\"")
        .skip(1)
        .collect();
    assert!(
        lines
            .iter()
            .all(|line| line.chars().count() <= PoWriter::WRAP_WIDTH)
    );
    assert_eq!(
        PoReader::read("wrapped.po", &written).unwrap().entries[0].source,
        long
    );
}

#[test]
fn template_merge_takes_references_and_drops_obsolete_entries() {
    let mut translations = PoReader::read(
        "es.po",
        "#: model:res.country,name:base.old\nmsgid \"Peru\"\nmsgstr \"Perú\"\n\nmsgid \"Gone\"\nmsgstr \"Ido\"\n",
    )
    .unwrap();
    let template = PoReader::read(
        "base.pot",
        "#. module: base\n#: model:res.country,name:base.pe\nmsgid \"Peru\"\nmsgstr \"\"\n",
    )
    .unwrap();
    translations.merge_template(&template);
    assert_eq!(translations.entries.len(), 1);
    assert_eq!(translations.entries[0].modules, ["base"]);
    assert_eq!(
        translations.entries[0].references,
        [PoReference::model("res.country", "name", "base.pe")]
    );
    assert_eq!(translations.entries[0].translation, "Perú");
}

#[test]
fn language_chain_follows_odoo() {
    for (language, expected) in [
        ("es_PE", vec!["es", "es_419", "es_PE"]),
        ("es_419", vec!["es", "es_419"]),
        ("es_ES", vec!["es", "es_ES"]),
        ("es", vec!["es", "es_419"]),
        ("zh_HK", vec!["zh", "zh_TW", "zh_HK"]),
        ("zh_CN", vec!["zh", "zh_CN"]),
        ("pt_BR", vec!["pt", "pt_BR"]),
        ("en_US", vec!["en", "en_US"]),
    ] {
        assert_eq!(
            TranslationFileChain::languages(language),
            expected,
            "{language}"
        );
    }
}

#[test]
fn chain_reads_i18n_then_i18n_extra_for_each_language() {
    let files = [
        ModuleTranslationFile::new("i18n/es_PE.po", ""),
        ModuleTranslationFile::new("i18n_extra/es.po", ""),
        ModuleTranslationFile::new("i18n/sale.pot", ""),
        ModuleTranslationFile::new("i18n/es_419.po", ""),
        ModuleTranslationFile::new("i18n/es.po", ""),
        ModuleTranslationFile::new("i18n/es_CL.po", ""),
    ];
    let chain: Vec<&str> = TranslationFileChain::files(&files, "es_PE")
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(
        chain,
        [
            "i18n/es.po",
            "i18n_extra/es.po",
            "i18n/es_419.po",
            "i18n/es_PE.po"
        ]
    );
    assert!(files[2].is_template() && files[2].language().is_none());
}

#[test]
fn xml_only_modules_ship_i18n_and_i18n_extra() {
    let module = DeclarativeModule::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/addons/partner_note"),
    )
    .unwrap();
    let files = module.translation_files();
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(
        paths,
        ["i18n/es.po", "i18n/partner_note.pot", "i18n_extra/es_PE.po"]
    );
    let chain: Vec<&str> = TranslationFileChain::files(&files, "es_PE")
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(chain, ["i18n/es.po", "i18n_extra/es_PE.po"]);
}
