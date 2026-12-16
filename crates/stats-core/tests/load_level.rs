use stats_core::LoadLevel;

#[test]
fn a_light_load_is_normal() {
    assert_eq!(LoadLevel::for_fraction(0.5), LoadLevel::Normal);
}

#[test]
fn just_below_three_quarters_is_normal() {
    assert_eq!(LoadLevel::for_fraction(0.749), LoadLevel::Normal);
}

#[test]
fn three_quarters_is_high() {
    assert_eq!(LoadLevel::for_fraction(0.75), LoadLevel::High);
}

#[test]
fn just_below_ninety_percent_is_high() {
    assert_eq!(LoadLevel::for_fraction(0.899), LoadLevel::High);
}

#[test]
fn ninety_percent_is_critical() {
    assert_eq!(LoadLevel::for_fraction(0.90), LoadLevel::Critical);
}

#[test]
fn a_full_load_is_critical() {
    assert_eq!(LoadLevel::for_fraction(1.0), LoadLevel::Critical);
}
