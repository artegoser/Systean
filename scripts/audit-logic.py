"""Compare Systean's parsed logical fragment with direct finite-model formulas."""

import json
import subprocess
from dataclasses import dataclass
from itertools import product
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
BOOLEANS = (False, True)


@dataclass(frozen=True)
class Model:
    people: tuple[bool, ...]
    alive: tuple[bool, ...]
    speaker_works: bool
    sight: tuple[bool, ...]

    @property
    def domain(self):
        return range(len(self.people))

    def sees(self, first, second):
        return self.sight[first * len(self.people) + second]

    @property
    def living_people(self):
        return sum(person and alive for person, alive in zip(self.people, self.alive))


def models():
    for size in (1, 2, 3):
        subsets = list(product(BOOLEANS, repeat=size))
        for people, alive, working in product(subsets, subsets, BOOLEANS):
            for sight in product(BOOLEANS, repeat=size * size):
                yield Model(people, alive, working, sight)


def analyze(mode, text):
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--locked", "--bin", "systean", "--", mode, text],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(result.stdout)


def evaluate(node, model, bindings=()):
    match node["type"]:
        case "bound_entity":
            return bindings[-1][1]
        case "bound_reference":
            return next(value for label, value in reversed(bindings) if label == node["name"])
        case "number":
            return int(node["exact"])
        case "word":
            pass
        case other:
            raise ValueError(f"Outside the audited fragment: {other}")
    root = node["root"]
    arguments = node["arguments"]

    def child(index):
        return evaluate(arguments[index], model, bindings)

    match root:
        case "mi":
            return 0
        case "per":
            return model.people[child(0)]
        case "viv":
            return model.alive[child(0)]
        case "rabot":
            assert child(0) == 0
            return model.speaker_works
        case "vedi":
            return model.sees(child(0), child(1))
        case "ne" | "fal":
            return not child(0)
        case "ver":
            return child(0)
        case "va":
            return child(0) and child(1)
        case "zo":
            return child(0) or child(1)
        case "imp":
            return not child(0) or child(1)
        case "ra" | "mu" | "rov" | "maks":
            body = arguments[-1]
            label = None
            domain = model.domain
            if body["type"] == "binding":
                label = body["name"]
                restriction = body.get("restriction")
                if restriction == "per":
                    domain = [value for value in domain if model.people[value]]
                elif restriction is not None:
                    raise ValueError(f"Outside the audited fragment: {restriction}")
                body = body["body"]
            values = [evaluate(body, model, (*bindings, (label, value))) for value in domain]
            if root == "ra":
                return all(values)
            if root == "mu":
                return any(values)
            if root == "rov":
                return sum(values) == child(0)
            return sum(values) <= child(0)
        case other:
            raise ValueError(f"Outside the audited fragment: {other}")


def audit_event_order():
    # The listener works twice. Each comparison can choose a different occurrence.
    occurrences = {"mi": [(2, 2)], "tu": [(1, 1), (4, 4)], "vera": [(3, 3)]}

    def work_periods(node):
        assert node["root"] == "rabot"
        subject, = node["arguments"]
        return occurrences[subject.get("name") or subject["root"]]

    def holds(node):
        first, second = node["arguments"]
        if node["root"] == "va":
            return holds(first) and holds(second)
        assert node["root"] == "dopo"
        return any(
            start > end
            for start, _ in work_periods(first)
            for _, end in work_periods(second)
        )

    chain = analyze("analyze", "Mi rabot dopo tu rabot va tu rabot dopo na Vera rabot.")
    conclusion = analyze("analyze", "Mi rabot dopo na Vera rabot.")
    assert holds(chain["meaning"])
    assert not holds(conclusion["meaning"])
    print("The repeated work predicate can select different occurrences in two dopo relations.")


def main():
    cases = [
        ("Maks 1 per viv va mi rabot.", lambda m: m.living_people <= 1 and m.speaker_works),
        (
            "Maks 1 ki ref per va ki ref viv va mi rabot ku ku.",
            lambda m: sum(p and a and m.speaker_works for p, a in zip(m.people, m.alive)) <= 1,
        ),
        ("Ra per viv.", lambda m: all(not p or a for p, a in zip(m.people, m.alive))),
        ("Ra na Vero per ki ref viv ku.", lambda m: all(not p or a for p, a in zip(m.people, m.alive))),
        ("Mu per viv.", lambda m: m.living_people > 0),
        ("Mu na Vero per ki ref viv ku.", lambda m: m.living_people > 0),
        ("Rov 2 per viv.", lambda m: m.living_people == 2),
        ("Rov 2 na Vero per ki ref viv ku.", lambda m: m.living_people == 2),
        (
            "Ra na Vero ki mu na Niko ki ref na Vero vedi ref na Niko ku ku.",
            lambda m: all(any(m.sees(x, y) for y in m.domain) for x in m.domain),
        ),
        (
            "Mu na Vero ki ra na Niko ki ref na Vero vedi ref na Niko ku ku.",
            lambda m: any(all(m.sees(x, y) for y in m.domain) for x in m.domain),
        ),
        ("Ver ki mi viv imp mi rabot ku.", lambda m: not m.alive[0] or m.speaker_works),
        ("Fal ki mi viv va mi rabot ku.", lambda m: not (m.alive[0] and m.speaker_works)),
        ("Ne ki mi viv zo mi rabot ku.", lambda m: not (m.alive[0] or m.speaker_works)),
    ]
    parsed = []
    for source, expected in cases:
        analysis = analyze("analyze", source)
        assert analyze("analyze", analysis["written"]) == analysis, source
        assert analyze("hear", analysis["pronunciation"]) == analysis, source
        parsed.append((source, analysis, expected))

    outer, inner = (analysis for _, analysis, _ in parsed[:2])
    countermodel = Model((True, True), (True, True), False, (False,) * 4)
    assert not evaluate(outer["meaning"], countermodel)
    assert evaluate(inner["meaning"], countermodel)
    assert outer["english"] != inner["english"]

    model_count = 0
    for model in models():
        for source, analysis, expected in parsed:
            actual = evaluate(analysis["meaning"], model)
            assert actual == expected(model), (source, model, actual)
        model_count += 1
    print(f"{len(parsed)} formulas across {model_count:,} models, {len(parsed) * model_count:,} matching truth values.")
    audit_event_order()


if __name__ == "__main__":
    main()
