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

#[test]
fn declarative_example_conforms_to_the_version_one_schema() {
    use pbs_plugin_protocol::package::PackageManifest;
    let schema = serde_json::from_str(include_str!(
        "../../docs/plugins/package-manifest.schema.json"
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let example: serde_json::Value =
        serde_json::from_str(include_str!("../../plugins/hello-pbs/manifest.json")).unwrap();
    assert!(validator.is_valid(&example));
    serde_json::from_value::<PackageManifest>(example.clone())
        .unwrap()
        .validate()
        .unwrap();
    for (value, expected) in [
        (serde_json::json!(42.0), true),
        (serde_json::json!(42.5), false),
        (serde_json::json!(1000001), false),
        (serde_json::json!("42"), false),
    ] {
        let mut manifest = example.clone();
        manifest["configuration"][2]["default"] = value;
        assert_eq!(validator.is_valid(&manifest), expected);
        assert_eq!(
            serde_json::from_value::<PackageManifest>(manifest)
                .unwrap()
                .validate()
                .is_ok(),
            expected
        );
    }
}
