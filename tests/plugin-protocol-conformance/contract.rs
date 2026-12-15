use pbs_plugin_protocol::Manifest;

#[test]
fn schema_and_validator_agree_at_contract_boundaries() {
    let schema =
        serde_json::from_str(include_str!("../../docs/plugins/manifest.schema.json")).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let example: serde_json::Value =
        serde_json::from_str(include_str!("../../docs/plugins/examples/pbsgui.json")).unwrap();
    let cases = [
        ("name", "é".repeat(120), true),
        ("name", "é".repeat(121), false),
        ("name", " ".repeat(4), false),
        ("name", "name\u{0085}".into(), false),
        ("name", "name\n".into(), false),
        ("name", "\u{feff}".into(), false),
        ("name", "\u{2028}Agent".into(), true),
        ("version", "4294967296.0.0".into(), true),
        ("version", format!("{}.0.0", "9".repeat(60)), true),
        ("version", format!("{}.0.0", "9".repeat(61)), false),
        ("version", "01.0.0".into(), false),
        ("version", "1.0.0\n".into(), false),
        ("id", "com..example".into(), false),
        ("id", "com.example-".into(), false),
        ("id", "com.é".into(), false),
        ("id", "com.example\n".into(), false),
    ];
    for (field, value, expected) in cases {
        let mut json = example.clone();
        json[field] = value.into();
        assert_eq!(validator.is_valid(&json), expected, "schema: {json}");
        assert_eq!(
            serde_json::from_value::<Manifest>(json.clone())
                .unwrap()
                .validate()
                .is_ok(),
            expected,
            "Rust: {json}"
        );
    }
}
