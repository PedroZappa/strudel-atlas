use strudel_atlas::model::{
    EntityCommon, FunctionEntity, MiniNotationEntity, PackageEntity, RecipeEntity, SourceRecord,
};

#[test]
fn valid_fixtures_deserialize() {
    let _common: EntityCommon =
        serde_json::from_str(include_str!("fixtures/valid/common.json")).unwrap();
    let _entity: EntityCommon =
        serde_json::from_str(include_str!("fixtures/valid/entity.json")).unwrap();
    let _function: FunctionEntity =
        serde_json::from_str(include_str!("fixtures/valid/function.json")).unwrap();
    let _method: FunctionEntity =
        serde_json::from_str(include_str!("fixtures/valid/method.json")).unwrap();
    let _mini: MiniNotationEntity =
        serde_json::from_str(include_str!("fixtures/valid/mini-notation.json")).unwrap();
    let _package: PackageEntity =
        serde_json::from_str(include_str!("fixtures/valid/package.json")).unwrap();
    let _recipe: RecipeEntity =
        serde_json::from_str(include_str!("fixtures/valid/recipe.json")).unwrap();
}

#[test]
fn invalid_common_fixtures_fail() {
    for json in [
        include_str!("fixtures/invalid/common-missing-description.json"),
        include_str!("fixtures/invalid/common-invalid-entity-type.json"),
        include_str!("fixtures/invalid/common-invalid-id-syntax.json"),
        include_str!("fixtures/invalid/common-id-prefix-conflict.json"),
        include_str!("fixtures/invalid/common-unknown-verification.json"),
        include_str!("fixtures/invalid/source-ref-unknown-field.json"),
        include_str!("fixtures/invalid/version-metadata-invalid.json"),
    ] {
        assert!(serde_json::from_str::<EntityCommon>(json).is_err());
    }
}

#[test]
fn invalid_domain_fixtures_fail() {
    assert!(
        serde_json::from_str::<FunctionEntity>(include_str!(
            "fixtures/invalid/function-missing-invocation.json"
        ))
        .is_err()
    );
    assert!(
        serde_json::from_str::<MiniNotationEntity>(include_str!(
            "fixtures/invalid/mini-notation-missing-symbol.json"
        ))
        .is_err()
    );
    assert!(
        serde_json::from_str::<PackageEntity>(include_str!(
            "fixtures/invalid/package-missing-package-id.json"
        ))
        .is_err()
    );
    assert!(
        serde_json::from_str::<RecipeEntity>(include_str!(
            "fixtures/invalid/recipe-missing-code.json"
        ))
        .is_err()
    );
    assert!(
        serde_json::from_str::<SourceRecord>(include_str!("fixtures/invalid/source-invalid.json"))
            .is_err()
    );
}
