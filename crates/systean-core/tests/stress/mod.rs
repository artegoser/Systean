use super::round_trip as assert_forms;
use systean_core::{Kind, Language, Meaning};

fn call(root: &str, arguments: impl Into<Vec<Meaning>>) -> Meaning {
    Meaning::Word {
        root: root.into(),
        arguments: arguments.into(),
    }
}

#[test]
fn operator_matrix_checks_each_tree_against_precedence() {
    let language = Language::standard().unwrap();
    let clauses = [
        "mi viv",
        "tu mov",
        "mi vedi tu",
        "ra per viv",
        "mi amori tu forte",
        "na lani audi mi",
    ];
    let meanings = clauses.map(|source| assert_forms(&language, source));
    // These are the specified relative priorities. The expected trees are built separately
    // from the parser and don't read back its binding strengths.
    let operators = [("imp", 0), ("hip", 0), ("zo", 1), ("va", 2)];
    for (a, first) in clauses.iter().enumerate() {
        for (b, middle) in clauses.iter().enumerate() {
            for (c, last) in clauses.iter().enumerate() {
                for (left, p) in operators {
                    for (right, q) in operators {
                        let [a, b, c] = [a, b, c].map(|index| meanings[index].clone());
                        let left_tree =
                            call(right, [call(left, [a.clone(), b.clone()]), c.clone()]);
                        let right_tree = call(left, [a, call(right, [b, c])]);
                        let plain = format!("{first} {left} {middle} {right} {last}");
                        let grouped_left = format!("ki {first} {left} {middle} ku {right} {last}");
                        let grouped_right = format!("{first} {left} ki {middle} {right} {last} ku");
                        assert_eq!(
                            assert_forms(&language, &plain),
                            if p >= q { &left_tree } else { &right_tree }.clone(),
                            "{plain}"
                        );
                        assert_eq!(
                            language.analyze(&grouped_left).unwrap().meaning,
                            left_tree,
                            "{grouped_left}"
                        );
                        assert_eq!(
                            language.analyze(&grouped_right).unwrap().meaning,
                            right_tree,
                            "{grouped_right}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn compact_forms_preserve_roles_scope_and_exact_numbers() {
    let language = Language::standard().unwrap();
    for (source, written, phonemes) in [
        ("Ra ki ref per imp ref viv ku.", "Ra per viv.", "ra per viv"),
        (
            "Rov 12 ki ref per va ref viv ku.",
            "Rov 12 per viv.",
            "rov dek ˈuno dva per viv",
        ),
        ("Mi bel ki tu viv ku.", "Mi bel tu viv.", "mi bel tu viv"),
        (
            "Mi bel ki tu viv zo tu mov ku.",
            "Mi bel ki tu viv zo tu mov ku.",
            "mi bel ki tu viv zo tu mov ku",
        ),
        (
            "Mi satis ki tu felis ku forte.",
            "Mi satis ki tu felis ku forte.",
            "mi ˈsatis ki tu ˈfelis ku ˈforte",
        ),
        ("1000005", "1000005", "ˈmega ˈuno pent"),
        ("0.7", "0.7", "nul dot sev"),
    ] {
        let analysis = language.analyze(source).unwrap();
        assert_eq!(analysis.written, written, "{source}");
        assert_eq!(analysis.pronunciation, phonemes, "{source}");
        assert_eq!(assert_forms(&language, source), analysis.meaning);
    }
}

#[test]
fn every_three_input_truth_function_round_trips() {
    let language = Language::standard().unwrap();
    let atoms = ["mi viv", "tu mov", "mi vedi tu"];
    let meanings = atoms.map(|source| assert_forms(&language, source));

    fn evaluate(formula: &Meaning, atoms: &[Meaning; 3], input: usize) -> bool {
        if let Some(position) = atoms.iter().position(|atom| atom == formula) {
            return input & (1 << position) != 0;
        }
        match formula {
            Meaning::Word { root, arguments } => match (root.as_str(), arguments.as_slice()) {
                ("ne", [value]) => !evaluate(value, atoms, input),
                ("va", [left, right]) => {
                    evaluate(left, atoms, input) & evaluate(right, atoms, input)
                }
                ("zo", [left, right]) => {
                    evaluate(left, atoms, input) | evaluate(right, atoms, input)
                }
                _ => panic!("Unexpected formula {formula:?}"),
            },
            _ => panic!("Unexpected formula {formula:?}"),
        }
    }

    let rows = (0..8)
        .map(|input| {
            let literals = atoms
                .iter()
                .enumerate()
                .map(|(position, atom)| {
                    if input & (1 << position) != 0 {
                        (*atom).to_owned()
                    } else {
                        format!("ne ki {atom} ku")
                    }
                })
                .collect::<Vec<_>>();
            format!("ki {} ku", literals.join(" va "))
        })
        .collect::<Vec<_>>();

    // The style check rejects a direct assertion of P and not P.
    let always_false = "ne ki mi viv zo mi ne viv ku";
    for truth_table in 0..=u8::MAX {
        let clauses = rows
            .iter()
            .enumerate()
            .filter_map(|(input, clause)| {
                (truth_table & (1 << input) != 0).then_some(clause.as_str())
            })
            .collect::<Vec<_>>();
        let source = if clauses.is_empty() {
            always_false.to_owned()
        } else {
            clauses.join(" zo ")
        };
        let formula = assert_forms(&language, &source);
        for input in 0..8 {
            assert_eq!(
                evaluate(&formula, &meanings, input),
                truth_table & (1 << input) != 0,
                "table {truth_table:08b}, input {input:03b}: {source}"
            );
        }
    }
}

#[test]
fn a_nested_quantifier_binds_both_ref_arguments_to_the_inner_entity() {
    let language = Language::standard().unwrap();
    let person = call("per", [Meaning::BoundEntity]);
    let self_meeting = call("mit", [Meaning::BoundEntity, Meaning::BoundEntity]);
    let inner = call("mu", [call("va", [person.clone(), self_meeting])]);
    assert_eq!(
        assert_forms(
            &language,
            "Ra ki ref per imp mu ki ref per va ref mit ref ku ku."
        ),
        call("ra", [call("imp", [person, inner])])
    );
}

#[test]
fn named_quantifiers_keep_two_participants_distinct() {
    let language = Language::standard().unwrap();
    let source =
        "Ra na Vero ki ref per imp mu na Niko ki ref per va ref na Vero mit ref na Niko ku ku.";
    let person = call("per", [Meaning::BoundEntity]);
    let relation = call(
        "mit",
        [
            Meaning::BoundReference {
                name: "vero".into(),
                kind: Kind::Entity,
            },
            Meaning::BoundReference {
                name: "niko".into(),
                kind: Kind::Entity,
            },
        ],
    );
    let inner = Meaning::Binding {
        name: "niko".into(),
        restriction: None,
        body: Box::new(call("va", [person.clone(), relation])),
    };
    let outer = Meaning::Binding {
        name: "vero".into(),
        restriction: None,
        body: Box::new(call("imp", [person, call("mu", [inner])])),
    };
    assert_eq!(assert_forms(&language, source), call("ra", [outer]));
    let inspection = language.inspect(source, false).unwrap();
    assert!(inspection.analysis.english.contains("Vero meets Niko"));
    for rejected in [
        "Mi mit ref na Niko.",
        "Ra na Niko ki mu na Niko ki ref viv ku ku.",
    ] {
        assert!(language.analyze(rejected).is_err(), "{rejected}");
    }
}

#[test]
fn coordination_recovers_the_last_subject_without_crossing_a_group() {
    let language = Language::standard().unwrap();
    for (short, full) in [
        ("Mi vedi tu va rabot.", "Mi vedi tu va mi rabot."),
        (
            "Na Vera vedi na Niko va na Niko rabot va bibe voda.",
            "Na Vera vedi na Niko va na Niko rabot va na Niko bibe voda.",
        ),
        (
            "Mi rabot aro yeri va bibe voda.",
            "Mi rabot aro yeri va mi bibe voda.",
        ),
        (
            "Ra na Neri per ki ref rabot va bibe voda ku.",
            "Ra na Neri per ki ref rabot va ref bibe voda ku.",
        ),
    ] {
        assert_eq!(
            assert_forms(&language, short),
            assert_forms(&language, full)
        );
        assert_eq!(language.analyze(full).unwrap().written, short);
    }
    for rejected in [
        "Mi vedi tu zo rabot.",
        "Ki mi rabot ku va bibe voda.",
        "Mi rabot va ki bibe voda ku.",
        "Mi rabot va ki tu viv ku va bibe voda.",
        "Kes kesi vedi tu va rabot?",
    ] {
        assert!(language.analyze(rejected).is_err(), "{rejected}");
    }
}

#[test]
fn event_order_keeps_two_occurrences_distinct_from_an_anchored_claim() {
    let language = Language::standard().unwrap();
    let departure = assert_forms(&language, "Mi parti na Stasion.");
    let arrival = assert_forms(&language, "Tu ven na Stasion aro yeri.");
    let alive = assert_forms(&language, "Mi viv.");
    let order = call("dopo", [departure, arrival]);
    assert_eq!(
        assert_forms(
            &language,
            "Mi parti na Stasion dopo tu ven na Stasion aro yeri va mi viv."
        ),
        call("va", [order.clone(), alive])
    );
    assert_eq!(
        assert_forms(
            &language,
            "Pre ki mi parti na Stasion dopo tu ven na Stasion aro yeri ku."
        ),
        call("pre", [order])
    );
    assert!(language.analyze("Mi parti na Stasion dopo yeri.").is_err());
}

#[test]
fn quantifiers_type_time_and_degree_references() {
    let language = Language::standard().unwrap();
    let time = call(
        "mu",
        [Meaning::Binding {
            name: "temo".into(),
            restriction: Some("temp".into()),
            body: Box::new(call(
                "aro",
                [
                    assert_forms(&language, "Mi mit tu."),
                    Meaning::BoundValue {
                        kind: Kind::Temporal,
                    },
                ],
            )),
        }],
    );
    assert_eq!(
        assert_forms(&language, "Mu na Temo temp ki mi mit tu aro ref ku."),
        time
    );
    let degree = Meaning::BoundReference {
        name: "grado".into(),
        kind: Kind::Intensity,
    };
    assert_eq!(
        assert_forms(
            &language,
            "Ne mu na Grado grad ki mi romat tu ref na Grado ku."
        ),
        call(
            "ne",
            [call(
                "mu",
                [Meaning::Binding {
                    name: "grado".into(),
                    restriction: Some("grad".into()),
                    body: Box::new(call("romat", [call("mi", []), call("tu", []), degree,])),
                }]
            )]
        )
    );
    for rejected in [
        "Mu na Temo temp ki ref rabot ku.",
        "Mu na Temo temp ki mi romat tu ref na Temo ku.",
        "Mu na Grado grad ki mi rabot aro ref ku.",
        "Mu na Neri rabot ki ref vedi mi ku.",
    ] {
        assert!(language.analyze(rejected).is_err(), "{rejected}");
    }
}

#[test]
fn calendar_dates_and_clock_ranges_are_exact_in_both_forms() {
    let language = Language::standard().unwrap();
    for (number, month) in [
        "ianu", "fevral", "marte", "april", "maio", "iuno", "iulio", "avgust", "septem", "oktober",
        "novem", "dekabr",
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            assert_forms(&language, &format!("16 {month} 2028")),
            Meaning::Temporal {
                value: format!("2028-{:02}-16", number + 1),
                interval: false,
            }
        );
    }
    assert_eq!(
        assert_forms(&language, "1 marte 2028 at 0:30 utu+3"),
        Meaning::Temporal {
            value: "2028-02-29T21:30:00Z".into(),
            interval: false
        },
    );
    let local = assert_forms(&language, "29 fevral 2028 at 8:30");
    assert_eq!(
        local,
        Meaning::Temporal {
            value: "2028-02-29T08:30:00".into(),
            interval: false
        }
    );
    assert_ne!(local, assert_forms(&language, "29 fevral 2028 at 8:30 utu"));
    assert_eq!(
        assert_forms(&language, "doman at 8:30"),
        Meaning::RelativeTime {
            days: 1,
            clock: Some("08:30:00".into()),
            offset_minutes: None
        }
    );
    assert_eq!(
        assert_forms(&language, "odi at 8:30 til 8:45 utu-5:30"),
        Meaning::RelativeInterval {
            start: Box::new(Meaning::RelativeTime {
                days: 0,
                clock: Some("08:30:00".into()),
                offset_minutes: Some(-330)
            }),
            end: Box::new(Meaning::RelativeTime {
                days: 0,
                clock: Some("08:45:00".into()),
                offset_minutes: Some(-330)
            }),
        },
    );
    for (days, word) in [
        (-4, "di -4"),
        (-3, "di -3"),
        (-2, "preyeri"),
        (-1, "yeri"),
        (0, "odi"),
        (1, "doman"),
        (2, "posdoman"),
        (3, "di +3"),
        (4, "di +4"),
    ] {
        assert_eq!(
            assert_forms(&language, word),
            Meaning::RelativeTime {
                days,
                clock: None,
                offset_minutes: None
            }
        );
    }
    for rejected in [
        "29 fevral 2027",
        "odi at 8:30 utu til odi at 9:15",
        "odi at 9:15 til 8:30 utu",
        "odi at 24:00 utu",
        "odi at 8:30 utu+14:30",
        "di 3",
    ] {
        assert!(language.analyze(rejected).is_err(), "{rejected}");
    }
}

#[test]
fn clock_ranges_can_end_on_a_stated_later_date() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        (
            "29 fevral 2028 at 23:00 til 1 marte 2028 at 1:00",
            "2028-02-29T23:00:00/2028-03-01T01:00:00",
        ),
        (
            "29 fevral 2028 til 1 marte 2028",
            "2028-02-29T00:00:00/2028-03-01T00:00:00",
        ),
        (
            "29 fevral 2028 at 23:00 til 1 marte 2028",
            "2028-02-29T23:00:00/2028-03-01T00:00:00",
        ),
    ] {
        assert_eq!(
            assert_forms(&language, source),
            Meaning::Temporal {
                value: expected.into(),
                interval: true
            }
        );
    }

    let relative = |days, clock: &str| {
        Box::new(Meaning::RelativeTime {
            days,
            clock: Some(clock.into()),
            offset_minutes: None,
        })
    };
    assert_eq!(
        assert_forms(&language, "odi at 23:00 til doman at 1:00"),
        Meaning::RelativeInterval {
            start: relative(0, "23:00:00"),
            end: relative(1, "01:00:00"),
        },
    );
    assert_eq!(
        assert_forms(&language, "odi at 8:30 til odi at 9:15"),
        assert_forms(&language, "odi at 8:30 til 9:15"),
    );
    for invalid in [
        "odi at 23:00 til 1:00",
        "doman at 1:00 til odi at 23:00",
        "1 marte 2028 at 1:00 til 29 fevral 2028 at 23:00",
    ] {
        let error = language.analyze(invalid).unwrap_err();
        assert!(
            error
                .detail()
                .contains("end of the interval must follow its start"),
            "{error}"
        );
    }
}

#[test]
fn a_time_anchor_marks_only_its_operand() {
    let language = Language::standard().unwrap();
    let meeting = call("mit", [call("mi", []), call("tu", [])]);
    let work = call("rabot", [call("tu", [])]);
    let date = Meaning::Temporal {
        value: "2028-02-29".into(),
        interval: false,
    };
    assert_eq!(assert_forms(&language, "Mi mit tu."), meeting);
    assert_eq!(
        assert_forms(&language, "Mi mit tu aro nau."),
        call("aro", [meeting.clone(), call("nau", [])])
    );
    assert_eq!(
        assert_forms(&language, "Mi mit tu aro 2028-02-29 va tu rabot."),
        call(
            "va",
            [call("aro", [meeting.clone(), date.clone()]), work.clone()]
        )
    );
    assert_eq!(
        assert_forms(&language, "Ki mi mit tu va tu rabot ku aro 2028-02-29."),
        call("aro", [call("va", [meeting, work]), date])
    );
}

#[test]
fn exact_numbers_and_unicode_quotes_round_trip() {
    let language = Language::standard().unwrap();
    for n in -512_i32..=512 {
        let source = if n < 0 {
            format!("-{m}.02500", m = n.unsigned_abs())
        } else {
            format!("{n}.02500")
        };
        let exact = format!("{n}.025");
        assert_eq!(assert_forms(&language, &source), Meaning::Number { exact });
    }
    let fragments = [
        "",
        "hello",
        " a  b ",
        "sit tis",
        "ń",
        "e\u{301}",
        "你好",
        "🌊",
        "\t",
        "\n",
        "\\",
        "“”",
        "\0",
        "\u{10ffff}",
    ];
    for first in fragments {
        for last in fragments {
            let text = format!("{first}{last}");
            let written = format!(
                "mi gov “{}”",
                text.replace('\\', "\\\\").replace('”', "\\”")
            );
            assert_eq!(
                assert_forms(&language, &written),
                call("gov", [call("mi", []), Meaning::Text { text }])
            );
        }
    }
}

#[test]
fn seeded_malformed_inputs_return_results_in_both_channels() {
    let language = Language::standard().unwrap();
    let tokens = [
        "mi",
        "tu",
        "ra",
        "ref",
        "ne",
        "kesi",
        "va",
        "zo",
        "na",
        "noma",
        "ki",
        "ku",
        "vedi",
        "aro",
        "prob",
        "num",
        "dva",
        "finum",
        "dat",
        "sit",
        "tis",
        "du",
        "peri",
        "0.5",
        "2024-02-29",
        "?",
        "!",
        ".",
        "“",
        "”",
        "\\",
        "🌊",
        "ˈvedi",
        "ʐ",
        "\0",
    ];
    let mut random = 0x8bef_2515u32;
    for case in 0..4096 {
        let source = (0..case % 21)
            .map(|_| {
                random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                tokens[(random >> 16) as usize % tokens.len()]
            })
            .collect::<Vec<_>>()
            .join(" ");
        for result in [language.analyze(&source), language.analyze_spoken(&source)] {
            if let Err(error) = result
                && let Some(span) = error.span()
            {
                assert!(
                    source.get(span.clone()).is_some(),
                    "{source:?}: {span:?}: {error}"
                );
            }
        }
    }
}

#[test]
fn names_do_not_inherit_measurement_symbol_restrictions() {
    let language = Language::standard().unwrap();
    assert_eq!(
        assert_forms(&language, "na a"),
        Meaning::Name { name: "a".into() }
    );
    assert_eq!(
        assert_forms(&language, "na a-mari"),
        Meaning::Name {
            name: "a-mari".into()
        }
    );
    assert!(language.analyze_spoken("uno a").is_err());
}

#[test]
fn shorthand_quantifier_binds_all_arguments_of_its_predicate() {
    let language = Language::standard().unwrap();
    assert_eq!(
        assert_forms(&language, "ra per don ref tu"),
        assert_forms(&language, "ra ki ref per imp ref don ref tu ku")
    );
    assert_eq!(
        assert_forms(&language, "ra per bel ki ref viv ku"),
        assert_forms(&language, "ra ki ref per imp ref bel ki ref viv ku ku")
    );
}

#[test]
fn truth_and_falsity_preserve_truth_conditions_and_scope() {
    let language = Language::standard().unwrap();
    for source in [
        "Mi viv va fal ki mi viv ku.",
        "Ver ki mi viv va mi ne viv ku.",
        "Ver mi viv va mi ne viv.",
        "Mi viv aro nau va fal mi viv aro nau.",
    ] {
        let error = language.analyze(source).unwrap_err();
        assert!(
            error.detail().contains("asserts a claim and its negation"),
            "{source}: {error}"
        );
    }

    for (source, english) in [
        (
            "Mi viv va fal tu viv.",
            "I am alive and it is false that you are alive.",
        ),
        (
            "Fal mi viv zo mi rabot.",
            "It is false that I am alive, or I work.",
        ),
        (
            "Fal ki mi viv zo mi rabot ku.",
            "It is false that (I am alive or I work).",
        ),
    ] {
        assert_forms(&language, source);
        assert_eq!(language.analyze(source).unwrap().english, english);
    }
}

#[test]
fn english_preserves_what_a_counted_quantifier_ranges_over() {
    let language = Language::standard().unwrap();
    let outer = "Maks 1 per viv va mi rabot.";
    let inner = "Maks 1 ki ref per va ki ref viv va mi rabot ku ku.";
    assert_ne!(
        assert_forms(&language, outer),
        assert_forms(&language, inner)
    );
    assert_eq!(
        language.analyze(outer).unwrap().english,
        "At most 1 person is alive, and I work."
    );
    assert_eq!(
        language.analyze(inner).unwrap().english,
        "At most 1 person satisfies this condition: (that person is alive and I work)."
    );
}

#[test]
fn named_entity_restrictions_and_quantifier_shorthand_agree() {
    let language = Language::standard().unwrap();
    for (short, named) in [
        ("ra per viv", "ra na Vero per ki ref viv ku"),
        ("mu per viv", "mu na Vero per ki ref na Vero viv ku"),
        ("rov 2 per viv", "rov 2 na Vero per ki ref viv ku"),
        ("mini 2 per viv", "mini 2 na Vero per ki ref viv ku"),
        ("maks 2 per viv", "maks 2 na Vero per ki ref viv ku"),
    ] {
        assert_forms(&language, short);
        assert_forms(&language, named);
        for (claim, denied) in [(short, named), (named, short)] {
            let source = format!("{claim} va ne ki {denied} ku");
            let error = language.analyze(&source).unwrap_err();
            assert!(
                error.detail().contains("asserts a claim and its negation"),
                "{source}: {error}"
            );
        }
    }
    assert_forms(
        &language,
        "Ra per viv va ne ki ra na Vero anim ki ref viv ku ku.",
    );
}

#[test]
fn english_preserves_number_agreement_and_query_gaps() {
    let language = Language::standard().unwrap();
    for (source, expected) in [
        ("ki mi skokata ku rep 1", "I jump, repeated 1 time"),
        ("ki mi skokata ku rep 2", "I jump, repeated 2 times"),
        (
            "bilet kosta 1 valyut",
            "A ticket costs 1 unit of a currency.",
        ),
        (
            "kes bilet kosta 2 kesi",
            "Which currency does a ticket cost 2 units of?",
        ),
        (
            "kes tu divida hleb kesi",
            "How many parts do you divide bread into?",
        ),
        ("mini 1 per viv", "At least 1 person is alive."),
        ("rov 3 per viv", "Exactly 3 people are alive."),
        (
            "rov 2 per rebion",
            "Exactly 2 people are children under 18.",
        ),
        ("rov 1 per rebion", "Exactly 1 person is a child under 18."),
        (
            "mu ki ref fail va mi vedi ref ku",
            "At least one file satisfies this condition: I see that file.",
        ),
        ("mi vedi mi", "I see myself."),
        ("kes tu vedi tu", "Do you see yourself?"),
        ("ra per vedi ref", "Every person sees themselves."),
        ("rov 2 per vedi ref", "Exactly 2 people see themselves."),
        ("per vedi per", "A person sees a person."),
        ("mi bel ki tu vedi mi ku", "I believe that you see me."),
        (
            "mu ki ref mov ku",
            "There is at least one entity for which that entity moves.",
        ),
        ("kes tu don kesi mi", "Who or what do you give to me?"),
        (
            "kes kesi amori mi forte",
            "Who or what feels a strong lasting attachment to me?",
        ),
        ("kes kesi felis vasto", "Who or what is intensely joyful?"),
        (
            "kes mi viv prob 0.3",
            "Is it true that the probability that I am alive is 0.3?",
        ),
        ("mi gov “alpha\\”beta”", "I say ‘alpha”beta’."),
    ] {
        assert_eq!(
            language.analyze(source).unwrap().english,
            expected,
            "{source}"
        );
    }
}

#[test]
fn a_calendar_interval_never_recurses_into_another_interval() {
    let language = Language::standard().unwrap();
    let malformed = "2024-01-01/".repeat(10_000) + "2024-01-01";
    assert!(language.analyze(&malformed).is_err());
    assert!(
        language
            .analyze("2024-01-01T04:00:00Z/2024-01-01T03:00:00Z")
            .is_err()
    );
    assert!(language.analyze("2100-02-29").is_err());
    for value in [
        "2000-02-29",
        "2400-02-29",
        "2024-01-01T23:59:59Z/2024-01-02T00:00:00Z",
    ] {
        assert_forms(&language, value);
    }
}

#[test]
fn written_and_spoken_grammar_markers_can_be_name_parts() {
    let language = Language::standard().unwrap();
    for name in ["sit", "tis", "du", "sit-tis-du", "noma-noma", "a-mari"] {
        assert_eq!(
            assert_forms(&language, &format!("na {name}")),
            Meaning::Name { name: name.into() }
        );
    }
}

#[test]
fn a_query_gets_its_type_from_the_consuming_slot_across_grouping() {
    let language = Language::standard().unwrap();
    assert_eq!(
        assert_forms(&language, "kes ki kesi ku vedi tu"),
        assert_forms(&language, "kes kesi vedi tu")
    );
    assert_eq!(
        assert_forms(&language, "kes mi vedi ki kesi ku"),
        assert_forms(&language, "kes mi vedi kesi")
    );
    assert!(language.analyze("kes kesi").is_err());
}

#[test]
fn long_clauses_and_spelled_quotes_have_controlled_limits() {
    let language = Language::standard().unwrap();
    let flat = ["mi viv"; 330].join(" va ");
    assert_forms(&language, &flat);
    let nested = format!("{}mi viv{}", "ki ".repeat(128), " ku".repeat(128));
    assert!(
        language
            .analyze(&nested)
            .unwrap_err()
            .to_string()
            .contains("nested too deeply")
    );
    let payload = "🌊字".repeat(512);
    assert_eq!(
        assert_forms(&language, &format!("“{payload}”")),
        Meaning::Text { text: payload }
    );
}

#[test]
fn english_retains_scope_when_one_clause_has_two_operators() {
    let language = Language::standard().unwrap();
    for (a, b) in [
        ("ki mi viv zo tu mov ku aro nau", "mi viv zo tu mov aro nau"),
        (
            "ki mi viv imp tu mov ku imp tu viv",
            "mi viv imp ki tu mov imp tu viv ku",
        ),
    ] {
        let a = language.analyze(a).unwrap();
        let b = language.analyze(b).unwrap();
        assert_ne!(a.meaning, b.meaning);
        assert_ne!(a.english, b.english);
    }
}

#[test]
fn a_count_is_a_nonnegative_integer() {
    let language = Language::standard().unwrap();
    for input in ["rov -1 per viv", "rov 1.5 per viv"] {
        assert!(
            language
                .analyze(input)
                .unwrap_err()
                .to_string()
                .contains("Count"),
            "{input}"
        );
    }
    assert_forms(&language, "rov 0 per viv");
}

#[test]
fn travel_plans_have_one_tree_across_names_counts_dates_and_grouping() {
    let language = Language::standard().unwrap();
    let people = [
        "Vera-Petrova",
        "Lev-Sokolov",
        "Niko-Rossi",
        "Alina-Morozova",
    ];
    let services = ["Aero-Ekspres", "Tren-Sed", "Nord-Metro"];
    let dates = [
        "2028-02-29",
        "2027-05-06T08:30:00Z",
        "2027-12-01T00:00:00Z/2027-12-07T00:00:00Z",
    ];
    let quantities = [
        (1, "uno"),
        (2, "dva"),
        (12, "dek uno dva"),
        (204, "hek dva kvar"),
    ];
    for (index, person) in people.iter().enumerate() {
        let recipient = people[(index + 1) % people.len()];
        for service in services {
            for date in dates {
                for (count, count_words) in quantities {
                    let booking = format!("na {person} reserva {count} na {service}");
                    let notification =
                        format!("na {person} vestel “Platform 3: выход” na {recipient}");
                    let appointment = format!("ki {booking} ku aro {date}");
                    let combined = format!("ki {appointment} ku va ki {notification} ku");
                    let meaning = assert_forms(&language, &combined);
                    let reservation = call(
                        "reserva",
                        [
                            Meaning::Name {
                                name: person.to_ascii_lowercase(),
                            },
                            Meaning::Number {
                                exact: count.to_string(),
                            },
                            Meaning::Name {
                                name: service.to_ascii_lowercase(),
                            },
                        ],
                    );
                    let time = Meaning::Temporal {
                        value: date.into(),
                        interval: date.contains('/'),
                    };
                    let anchor = call("aro", [reservation, time]);
                    let message = call(
                        "vestel",
                        [
                            Meaning::Name {
                                name: person.to_ascii_lowercase(),
                            },
                            Meaning::Text {
                                text: "Platform 3: выход".into(),
                            },
                            Meaning::Name {
                                name: recipient.to_ascii_lowercase(),
                            },
                        ],
                    );
                    assert_eq!(meaning, call("va", [anchor, message]), "{combined}");
                    let with_words = combined.replacen(
                        &format!("reserva {count}"),
                        &format!("reserva {count_words}"),
                        1,
                    );
                    assert_eq!(
                        assert_forms(&language, &with_words),
                        meaning,
                        "{with_words}"
                    );
                    let different = format!("ki {booking} va {notification} ku aro {date}");
                    assert_ne!(assert_forms(&language, &different), meaning, "{different}");
                }
            }
        }
    }
}
