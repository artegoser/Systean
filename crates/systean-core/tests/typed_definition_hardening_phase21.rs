use systean_core::spec::{TypedCompileError, compile_typed_sources};

fn compile(source: &str) -> Result<systean_core::spec::TypedSemanticPackage, Vec<TypedCompileError>> {
    compile_typed_sources([("phase21.semsys".to_owned(), source.to_owned())])
}

#[test]
fn definitions_reject_wrong_direct_argument_types() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        primitive logic.not($value: Proposition) -> Proposition;
        def broken($entity: Entity) -> Proposition = logic.not($entity);
    "#)
    .expect_err("Entity must not satisfy a Proposition parameter");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::DefinitionTypeMismatch { symbol, path, expected, actual, .. }
            if symbol == "broken"
                && path.contains("call[logic.not].arg[0]")
                && expected == "Proposition"
                && actual == "Entity"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn definitions_reject_wrong_nested_call_types_even_when_outer_arity_is_valid() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        primitive logic.not($value: Proposition) -> Proposition;
        primitive wrap($value: Proposition) -> Proposition;
        def broken($entity: Entity) -> Proposition = wrap(logic.not($entity));
    "#)
    .expect_err("nested calls must be checked recursively");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::DefinitionTypeMismatch { symbol, path, .. }
            if symbol == "broken"
                && path.contains("call[wrap].arg[0]")
                && path.contains("call[logic.not].arg[0]")
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn definitions_reject_wrong_result_types() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        primitive per($entity: Entity) -> Proposition;
        def broken($entity: Entity) -> Entity = per($entity);
    "#)
    .expect_err("definition result must match its declared result type");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::InvalidDefinitionResultType { symbol, expected, actual, .. }
            if symbol == "broken" && expected == "Entity" && actual == "Proposition"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn definitions_reject_invoking_non_function_values() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        def broken($entity: Entity) -> Proposition = $entity($entity);
    "#)
    .expect_err("only function-typed values may be invoked");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::InvalidHigherOrderApplication { symbol, actual, .. }
            if symbol == "broken" && actual == "Entity"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn definitions_reject_wrong_higher_order_argument_types() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        def broken(
            $predicate: fn(value: Entity) -> Proposition,
            $content: Proposition
        ) -> Proposition = $predicate($content);
    "#)
    .expect_err("higher-order invocation arguments must be checked");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::DefinitionTypeMismatch { symbol, path, expected, actual, .. }
            if symbol == "broken"
                && path.contains("invoke.arg[0]")
                && expected == "Entity"
                && actual == "Proposition"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn definitions_accept_declared_subtypes_in_supertype_positions() {
    compile(r#"
        type Entity;
        type Person;
        subtype Person: Entity;
        def widen($person: Person) -> Entity = $person;
    "#)
    .expect("a declared subtype must be assignable to its supertype");
}

#[test]
fn generic_calls_reject_conflicting_type_instantiations() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        primitive same<T>($left: $T, $right: $T) -> Proposition;
        def broken($entity: Entity, $claim: Proposition) -> Proposition = same($entity, $claim);
    "#)
    .expect_err("one generic type parameter cannot instantiate to two unrelated types");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::InvalidSubtypeSubstitution { symbol, expected, actual, .. }
            if symbol == "broken" && expected == "Entity" && actual == "Proposition"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn constructor_fields_are_type_checked() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        data Box { boxed($value: Entity); }
        def broken($claim: Proposition) -> Box = Box.boxed($claim);
    "#)
    .expect_err("constructor fields must be checked against their declaration");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::DefinitionTypeMismatch { symbol, path, expected, actual, .. }
            if symbol == "broken"
                && path.contains("constructor[Box.boxed].field[0]")
                && expected == "Entity"
                && actual == "Proposition"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn definition_literals_require_declared_literal_types() {
    let errors = compile(r#"
        type Number;
        def answer : Number = 42;
    "#)
    .expect_err("literal use in definitions must have a declared semantic type");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::UntypedDefinitionLiteral { symbol, .. } if symbol == "answer"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn generic_and_higher_order_definitions_still_compile_when_well_typed() {
    compile(r#"
        type Entity;
        type Proposition;
        intrinsic hole<T> : $T;
        def keep<T>($value: $T) -> $T = $value;
        def make_constant($content: Proposition) -> fn(value: Entity) -> Proposition =
            fn ($entity: Entity) => $content;
        def apply(
            $predicate: fn(value: Entity) -> Proposition,
            $value: Entity
        ) -> Proposition = $predicate($value);
        def unresolved<T> : $T = hole();
    "#)
    .expect("valid generic and higher-order definitions must remain accepted");
}

#[test]
fn generic_binding_accepts_a_later_subtype_of_the_bound_supertype() {
    compile(r#"
        type Entity;
        type Person;
        type Proposition;
        subtype Person: Entity;
        primitive same<T>($left: $T, $right: $T) -> Proposition;
        def valid($entity: Entity, $person: Person) -> Proposition = same($entity, $person);
    "#)
    .expect("a later subtype argument must satisfy an already-bound generic supertype");
}

#[test]
fn returned_function_body_mismatches_are_not_reported_as_top_level_result_mismatches() {
    let errors = compile(r#"
        type Entity;
        type Proposition;
        primitive per($entity: Entity) -> Proposition;
        def broken($entity: Entity) -> fn(value: Entity) -> Entity =
            fn ($value: Entity) => per($value);
    "#)
    .expect_err("the returned function body must still be type checked");

    assert!(errors.iter().any(|error| matches!(error,
        TypedCompileError::DefinitionTypeMismatch { symbol, path, expected, actual, .. }
            if symbol == "broken"
                && path.ends_with("lambda.body.lambda.body")
                && expected == "Entity"
                && actual == "Proposition"
    )), "unexpected errors: {errors:#?}");
    assert!(!errors.iter().any(|error| matches!(error,
        TypedCompileError::InvalidDefinitionResultType { symbol, .. } if symbol == "broken"
    )), "nested returned-function mismatch was misclassified: {errors:#?}");
}
