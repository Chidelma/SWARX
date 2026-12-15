use stats_core::PercentList;

#[test]
fn lists_each_fraction_as_a_whole_percent() {
    assert_eq!(PercentList::describe(&[0.0, 0.254, 1.0]), "0%, 25%, 100%");
}

#[test]
fn gives_empty_text_for_no_values() {
    assert_eq!(PercentList::describe(&[]), "");
}
