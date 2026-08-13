use systean_core::spec::{TypedCompileError, compile_typed_sources};

fn compile(source: &str) -> Result<systean_core::spec::TypedSemanticPackage, Vec<TypedCompileError>> {
    compile_typed_sources([("phase21-surface.semsys".to_owned(), source.to_owned())])
}

#[test]
fn bare_capture_requires_a_text_compatible_parameter() {
    let errors = compile(r#"
        type Entity;
        type Text;
        word bad($payload: Entity) -> Entity {
            form _ $payload;
            capture $payload bare;
        }
    "#)
    .expect_err("bare tokens elaborate as Text and cannot fill an Entity slot");

    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidSurfaceCapture { word, message }
            if word == "bad" && message.contains("produces Text") && message.contains("Entity")
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn bare_capture_accepts_text_and_text_supertypes() {
    compile(r#"
        type Value;
        type Text;
        subtype Text: Value;
        word exact($payload: Text) -> Value {
            form _ $payload;
            capture $payload bare;
        }
        word widened($payload: Value) -> Value {
            form _ $payload;
            capture $payload bare;
        }
    "#)
    .expect("captured Text may fill Text or an explicitly declared supertype");
}

#[test]
fn binder_parameter_must_return_proposition() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        primitive combine($left: Entity, $right: Entity) -> Entity;
        word bad($predicate: fn(value: Entity) -> Entity) -> Proposition {
            form _ @restriction;
            bind $predicate using combine;
        }
    "#)
    .expect_err("surface binders are predicate binders, not arbitrary functions");

    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidSurfaceBinder { word, message }
            if word == "bad" && message.contains("returning Proposition")
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn outer_surface_constructions_must_return_utterance() {
    let errors = compile(r#"
        type Proposition;
        type Utterance;
        word bad($content: Proposition) -> Proposition {
            form _ $content;
            outer;
        }
    "#)
    .expect_err("outer placement is reserved for utterance-level constructions");

    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidSurfaceType { word, message }
            if word == "bad" && message.contains("must return Utterance")
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn semantic_definition_errors_stop_before_surface_projection() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        primitive logic.not($value: Proposition) -> Proposition;
        word broken($entity: Entity) -> Proposition = logic.not($entity) {
            form _ $missing;
        }
    "#)
    .expect_err("the semantic layer must fail before malformed surface projection runs");

    assert!(errors.iter().any(|error| matches!(error, TypedCompileError::DefinitionTypeMismatch { .. })));
    assert!(!errors.iter().any(|error| matches!(
        error,
        TypedCompileError::UnknownSurfaceParameter { .. }
            | TypedCompileError::MissingSurfaceParameter { .. }
            | TypedCompileError::InvalidSurfaceRootCount { .. }
    )), "surface validation ran before semantic rejection: {errors:#?}");
}

#[test]
fn semantic_definition_errors_stop_before_effect_projection() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        type Utterance;
        primitive logic.not($value: Proposition) -> Proposition;
        word broken($entity: Entity) -> Proposition = logic.not($entity);
        effect broken { act question($missing); }
    "#)
    .expect_err("effects must not compile on top of invalid semantic definitions");

    assert!(errors.iter().any(|error| matches!(error, TypedCompileError::DefinitionTypeMismatch { .. })));
    assert!(!errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffectParameter { .. } | TypedCompileError::InvalidEffect { .. }
    )), "effect validation ran before semantic rejection: {errors:#?}");
}

#[test]
fn valid_typed_surface_contracts_remain_accepted() {
    compile(r#"
        type Entity;
        type Proposition;
        type Text;
        type Utterance;
        primitive logic.and($left: Proposition, $right: Proposition) -> Proposition;
        word name($payload: Text) -> Entity {
            form _ $payload;
            capture $payload bare;
        }
        word every($predicate: fn(value: Entity) -> Proposition) -> Proposition {
            form _ @restriction;
            bind $predicate using logic.and;
        }
        word ask($content: Proposition) -> Utterance {
            form _ $content;
            outer;
        }
    "#)
    .expect("valid capture, binder and outer contracts must compile");
}
