use systean_core::spec::{TypedCompileError, compile_typed_sources};

fn compile(source: &str) -> Result<systean_core::spec::TypedSemanticPackage, Vec<TypedCompileError>> {
    compile_typed_sources([("phase21-effects.semsys".to_owned(), source.to_owned())])
}

const TYPES: &str = r#"
    type Entity;
    type Proposition;
    type Number;
    type Utterance;
    type SubjectiveExperience;
"#;

#[test]
fn proposition_acts_reject_non_proposition_parameters() {
    for act in ["assertion", "question", "command", "request"] {
        let source = format!(
            "{TYPES} word bad($content: Entity) -> Utterance {{ form _ $content; outer; }} effect bad {{ act {act}($content); }}"
        );
        let errors = compile(&source).expect_err("proposition act must reject Entity content");
        assert!(errors.iter().any(|error| matches!(
            error,
            TypedCompileError::InvalidEffectType { target, expected, actual, .. }
                if target == "bad" && expected == "Proposition" && actual == "Entity"
        )), "{act}: unexpected errors: {errors:#?}");
    }
}

#[test]
fn expressive_requires_subjective_experience() {
    let source = format!(
        "{TYPES} word bad($state: Proposition) -> Utterance {{ form _ $state; outer; }} effect bad {{ act expressive($state); }}"
    );
    let errors = compile(&source).expect_err("expressive act must reject a plain Proposition");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffectType { expected, actual, .. }
            if expected == "SubjectiveExperience" && actual == "Proposition"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn repair_acts_require_number_targets_and_proposition_content() {
    let source = format!(
        "{TYPES} word bad($target: Entity, $replacement: Entity) -> Utterance {{ form $target _ $replacement; precedence 1; outer; }} effect bad {{ act correction($target, $replacement); repair replace $target $replacement; }}"
    );
    let errors = compile(&source).expect_err("repair target/content types are part of the effect contract");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffectType { expected, actual, .. }
            if expected == "Number" && actual == "Entity"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn correction_and_clarification_replacement_content_must_be_propositional() {
    for act in ["correction", "clarification"] {
        let source = format!(
            "{TYPES} word bad($target: Number, $content: Entity) -> Utterance {{ form $target _ $content; precedence 1; outer; }} effect bad {{ act {act}($target, $content); }}"
        );
        let errors = compile(&source).expect_err("repair act content must be Proposition");
        assert!(errors.iter().any(|error| matches!(
            error,
            TypedCompileError::InvalidEffectType { expected, actual, .. }
                if expected == "Proposition" && actual == "Entity"
        )), "{act}: unexpected errors: {errors:#?}");
    }
}

#[test]
fn retraction_targets_are_typed_as_utterance_numbers() {
    let source = format!(
        "{TYPES} word bad($target: Entity) -> Utterance {{ form _ $target; outer; }} effect bad {{ act retraction($target); repair retract $target; }}"
    );
    let errors = compile(&source).expect_err("retraction target must be Number");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffectType { expected, actual, .. }
            if expected == "Number" && actual == "Entity"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn commit_requires_proposition_content() {
    let source = format!(
        "{TYPES} word bad($content: Entity) -> Utterance {{ form _ $content; outer; }} effect bad {{ act question($content); commit $content; }}"
    );
    let errors = compile(&source).expect_err("ill-typed content must fail before runtime pragmatics");
    assert!(errors.iter().any(|error| matches!(error, TypedCompileError::InvalidEffectType { .. })),
        "unexpected errors: {errors:#?}");
}

#[test]
fn require_contains_requires_proposition_container_content() {
    let source = format!(r#"
        {TYPES}
        word focus<T>($target: $T, $content: Proposition, $wrong_container: Entity) -> Utterance {{
            form $target _ $content $wrong_container;
            outer;
        }}
        effect focus {{
            act focus($target, $content);
            require_contains $wrong_container $target;
        }}
    "#);
    let errors = compile(&source).expect_err("require_contains searches within Proposition content");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffectType { instruction, expected, actual, .. }
            if instruction == "require_contains" && expected == "Proposition" && actual == "Entity"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn repair_directive_replacement_is_checked_even_when_the_act_is_well_typed() {
    let source = format!(r#"
        {TYPES}
        word bad($target: Number, $content: Proposition, $wrong_replacement: Entity) -> Utterance {{
            form $target _ $content $wrong_replacement;
            outer;
        }}
        effect bad {{
            act correction($target, $content);
            repair replace $target $wrong_replacement;
        }}
    "#);
    let errors = compile(&source).expect_err("repair replacement directive must be Proposition");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffectType { instruction, expected, actual, .. }
            if instruction == "repair value" && expected == "Proposition" && actual == "Entity"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn choice_operator_must_be_a_binary_proposition_combiner() {
    let source = format!(r#"
        {TYPES}
        primitive bad_choice($left: Entity, $right: Entity) -> Proposition;
        word ask($content: Proposition) -> Utterance {{ form _ $content; outer; }}
        effect ask {{ act question($content); choice bad_choice; }}
    "#);
    let errors = compile(&source).expect_err("choice operator signature must be typed");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffect { target, message }
            if target == "ask" && message.contains("choice operator")
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn choice_is_rejected_outside_question_effects() {
    let source = format!(r#"
        {TYPES}
        primitive either($left: Proposition, $right: Proposition) -> Proposition;
        word say($content: Proposition) -> Utterance {{ form _ $content; outer; }}
        effect say {{ act command($content); choice either; }}
    "#);
    let errors = compile(&source).expect_err("choice metadata belongs only to questions");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffect { message, .. } if message.contains("only in a question")
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn focus_and_topic_require_structural_presence_guards() {
    for act in ["focus", "topic"] {
        let source = format!(
            "{TYPES} word mark<T>($target: $T, $content: Proposition) -> Utterance {{ form $target _ $content; precedence 2; outer; }} effect mark {{ act {act}($target, $content); }}"
        );
        let errors = compile(&source).expect_err("focus/topic must not bypass target-presence validation");
        assert!(errors.iter().any(|error| matches!(
            error,
            TypedCompileError::InvalidEffect { message, .. } if message.contains("must require")
        )), "{act}: unexpected errors: {errors:#?}");
    }
}

#[test]
fn effect_targets_must_return_utterances() {
    let source = format!(
        "{TYPES} word bad($content: Proposition) -> Proposition; effect bad {{ act assertion($content); }}"
    );
    let errors = compile(&source).expect_err("an effect-bound surface operator must produce an Utterance");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffectType { instruction, expected, actual, .. }
            if instruction == "effect target result" && expected == "Utterance" && actual == "Proposition"
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn default_effect_requires_the_assertion_wrapper_contract_and_program() {
    let source = format!(r#"
        {TYPES}
        primitive wrap($content: Entity) -> Utterance;
        effect wrap {{ act assertion($content); }}
        default effect wrap;
    "#);
    let errors = compile(&source).expect_err("default effect input must be Proposition");
    assert!(errors.iter().any(|error| matches!(error, TypedCompileError::InvalidEffectType { .. })),
        "unexpected errors: {errors:#?}");
}

#[test]
fn default_effect_requires_an_effect_program() {
    let source = format!(r#"
        {TYPES}
        primitive wrap($content: Proposition) -> Utterance;
        default effect wrap;
    "#);
    let errors = compile(&source).expect_err("default effect cannot name a symbol without an effect body");
    assert!(errors.iter().any(|error| matches!(
        error,
        TypedCompileError::InvalidEffect { target, message }
            if target == "wrap" && message.contains("compiled effect program")
    )), "unexpected errors: {errors:#?}");
}

#[test]
fn well_typed_effect_programs_compile() {
    let source = format!(r#"
        {TYPES}
        primitive assert($content: Proposition) -> Utterance;
        primitive either($left: Proposition, $right: Proposition) -> Proposition;
        word ask($content: Proposition) -> Utterance {{ form _ $content; outer; }}
        word focus<T>($target: $T, $content: Proposition) -> Utterance {{ form $target _ $content; precedence 2; outer; }}
        effect assert {{ act assertion($content); commit $content; }}
        default effect assert;
        effect ask {{ act question($content); choice either; }}
        effect focus {{ act focus($target, $content); require_contains $content $target; commit $content; }}
    "#);
    compile(&source).expect("typed effect contracts should accept the valid programs");
}
