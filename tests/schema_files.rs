use serde_json::Value;
use std::fs;

#[test]
fn schema_files_are_valid_json_with_expected_metadata() {
    for path in [
        "schemas/common.schema.json",
        "schemas/entity.schema.json",
        "schemas/function.schema.json",
        "schemas/mini-notation.schema.json",
        "schemas/package.schema.json",
        "schemas/recipe.schema.json",
    ] {
        let text = fs::read_to_string(path).expect("schema file should be readable");
        let schema: Value = serde_json::from_str(&text).expect("schema should be valid JSON");
        assert!(schema.is_object(), "{path} should be a JSON object");
        assert_eq!(
            schema["$schema"].as_str(),
            Some("https://json-schema.org/draft/2020-12/schema"),
            "{path} should declare JSON Schema 2020-12"
        );
        assert!(
            schema["$id"]
                .as_str()
                .is_some_and(|id| id.contains("/v1/")),
            "{path} should have a versioned $id"
        );
        assert!(
            schema["title"].as_str().is_some(),
            "{path} should have a title"
        );
    }
}

#[test]
fn common_schema_defines_shared_contracts() {
    let text = fs::read_to_string("schemas/common.schema.json").unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let defs = schema["$defs"].as_object().unwrap();

    for name in [
        "Identifier",
        "EntityType",
        "VerificationStatus",
        "SourceType",
        "RelationshipType",
        "SourceRef",
        "RelationshipRef",
        "Example",
        "Parameter",
        "VersionMetadata",
        "EntityCommon",
    ] {
        assert!(defs.contains_key(name), "common schema should define {name}");
    }
}
