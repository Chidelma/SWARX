use swarx_core::{LocaleSources, TextCatalog, TextKey, TextTable};

fn english() -> TextTable {
    TextTable::parse(LocaleSources::find("en"))
}

fn french() -> TextTable {
    TextTable::parse(LocaleSources::find("fr"))
}

fn missing_names(table: &TextTable) -> Vec<&'static str> {
    TextKey::ALL
        .iter()
        .map(|key| key.name())
        .filter(|name| table.get(name).is_none())
        .collect()
}

fn unknown_names(table: &TextTable) -> Vec<&str> {
    let known: Vec<&str> = TextKey::ALL.iter().map(|key| key.name()).collect();
    table
        .names()
        .into_iter()
        .filter(|name| !known.contains(name))
        .collect()
}

#[test]
fn english_table_has_every_key() {
    assert_eq!(missing_names(&english()), Vec::<&str>::new());
}

#[test]
fn english_table_has_no_unknown_names() {
    assert_eq!(unknown_names(&english()), Vec::<&str>::new());
}

#[test]
fn english_is_one_of_the_built_in_languages() {
    assert!(LocaleSources::languages().contains(&"en"));
}

#[test]
fn a_locale_with_region_and_encoding_uses_its_language() {
    let catalog = TextCatalog::for_locale("en_US.UTF-8");
    assert_eq!(catalog.text(TextKey::BatteryCharging), "Charging");
}

#[test]
fn an_unknown_language_falls_back_to_english() {
    let catalog = TextCatalog::for_locale("xx-YY");
    assert_eq!(catalog.text(TextKey::MeterMemory), "Memory");
}

#[test]
fn a_chosen_table_wins_over_english() {
    let chosen = TextTable::parse("meter.memory = Speicher\n");
    let catalog = TextCatalog::from_tables(chosen, english());
    assert_eq!(catalog.text(TextKey::MeterMemory), "Speicher");
}

#[test]
fn a_text_missing_from_the_chosen_table_comes_from_english() {
    let chosen = TextTable::parse("meter.memory = Speicher\n");
    let catalog = TextCatalog::from_tables(chosen, english());
    assert_eq!(catalog.text(TextKey::MeterDisk), "Disk");
}

#[test]
fn a_text_missing_everywhere_shows_its_key_name() {
    let catalog = TextCatalog::from_tables(TextTable::default(), TextTable::default());
    assert_eq!(catalog.text(TextKey::MeterDisk), "meter.disk");
}

#[test]
fn fill_puts_values_into_the_template() {
    let catalog = TextCatalog::for_locale("en");
    let text = catalog.fill(TextKey::DurationHours, &[("hours", "2"), ("minutes", "5")]);
    assert_eq!(text, "2 h 5 min");
}

#[test]
fn the_parser_keeps_equal_signs_inside_a_text() {
    let table = TextTable::parse("sample = a = b\n\nbroken line\n");
    assert_eq!(table.get("sample"), Some("a = b"));
    assert_eq!(table.names(), vec!["sample"]);
}

#[test]
fn french_table_has_every_key() {
    assert_eq!(missing_names(&french()), Vec::<&str>::new());
}

#[test]
fn french_table_has_no_unknown_names() {
    assert_eq!(unknown_names(&french()), Vec::<&str>::new());
}

#[test]
fn french_is_one_of_the_built_in_languages() {
    assert!(LocaleSources::languages().contains(&"fr"));
}

#[test]
fn a_french_canadian_locale_uses_french() {
    let catalog = TextCatalog::for_locale("fr_CA.UTF-8");
    assert_eq!(catalog.text(TextKey::BatteryCharging), "En charge");
}

#[test]
fn french_fills_its_own_templates() {
    let catalog = TextCatalog::for_locale("fr-FR");
    assert_eq!(
        catalog.fill(TextKey::HostCoreCount, &[("count", "8")]),
        "8 c\u{153}urs"
    );
}
