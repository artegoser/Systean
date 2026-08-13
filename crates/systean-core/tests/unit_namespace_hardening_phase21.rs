use systean_core::units::{UnitsConfig, UnitsConfigError};

fn parse(source: &str) -> Result<UnitsConfig, UnitsConfigError> {
    UnitsConfig::from_toml(source)
}

#[test]
fn unit_ids_are_unique_under_the_same_case_folding_as_runtime_lookup() {
    let errors = parse(r#"
        [[units]]
        id = "Meter"
        symbol = "m"
        spoken = "metr"

        [[units]]
        id = "meter"
        symbol = "cm"
        spoken = "santimetr"
    "#)
    .expect_err("runtime lookup lowercases IDs, so case-only duplicates must be rejected");

    assert!(matches!(errors, UnitsConfigError::Invalid(message) if message.contains("duplicate unit id")));
}

#[test]
fn unit_id_and_other_unit_spoken_alias_share_one_validated_lookup_namespace() {
    let errors = parse(r#"
        [[units]]
        id = "meter"
        symbol = "m"
        spoken = "metr"

        [[units]]
        id = "second"
        symbol = "s"
        spoken = "meter"
    "#)
    .expect_err("cross-field collisions would otherwise silently overwrite UnitRegistry::by_name");

    assert!(matches!(errors, UnitsConfigError::Invalid(message) if message.contains("unit lookup name `meter` collides")));
}

#[test]
fn cross_field_collision_rejection_is_independent_of_unit_order() {
    for source in [
        r#"
            [[units]]
            id = "meter"
            symbol = "m"
            spoken = "metr"
            [[units]]
            id = "second"
            symbol = "s"
            spoken = "meter"
        "#,
        r#"
            [[units]]
            id = "second"
            symbol = "s"
            spoken = "meter"
            [[units]]
            id = "meter"
            symbol = "m"
            spoken = "metr"
        "#,
    ] {
        assert!(parse(source).is_err(), "lookup collision must not depend on insertion order");
    }
}

#[test]
fn one_unit_may_intentionally_use_the_same_id_and_spoken_lookup_name() {
    parse(r#"
        [[units]]
        id = "meter"
        symbol = "m"
        spoken = "meter"
    "#)
    .expect("two aliases of one unit resolve to the same UnitId and are not ambiguous");
}

#[test]
fn written_symbols_remain_a_separate_case_folded_namespace() {
    let errors = parse(r#"
        [[units]]
        id = "meter"
        symbol = "M"
        spoken = "metr"

        [[units]]
        id = "second"
        symbol = "m"
        spoken = "sek"
    "#)
    .expect_err("written symbol grammar already resolves symbols case-insensitively");

    assert!(matches!(errors, UnitsConfigError::Invalid(message) if message.contains("duplicate unit symbol")));
}
