import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { linkedSentences } from '../src/lib/examples.js';
import { exerciseAt, exercisesPerLesson, lessons, practiceAnalysis } from '../src/lib/lessons.ts';
import { dictionary_json, inspect_text_json, initSync } from '../src/lib/wasm/pkg/systean_wasm.js';

initSync({
	module: readFileSync(new URL('../src/lib/wasm/pkg/systean_wasm_bg.wasm', import.meta.url))
});

const analyze = (source, spoken = false) =>
	practiceAnalysis(JSON.parse(inspect_text_json(source, spoken)));
const dictionary = JSON.parse(dictionary_json());

test('English style changes the rendering and its links for written and spoken input', () => {
	const source = 'Na Vera jensina va moloden mi. Ela timor kota.';
	const inspect = (text, spoken, natural) => JSON.parse(inspect_text_json(text, spoken, natural));
	const exact = inspect(source, false);
	assert.deepEqual(exact, inspect(source, false, false));
	assert.equal(exact[1].analysis.english, 'Vera feels fear of a domestic cat.');
	const phonemes = exact.map((part) => part.analysis.pronunciation).join(' du ');
	for (const [input, spoken] of [
		[source, false],
		[phonemes, true]
	]) {
		const original = inspect(input, spoken, false);
		const reading = inspect(input, spoken, true);
		assert.deepEqual(
			reading.map((part) => part.analysis.english),
			['Vera is a young woman.', 'She fears a cat.']
		);
		for (const [i, part] of reading.entries()) {
			assert.deepEqual(part.analysis.meaning, original[i].analysis.meaning);
			assert.deepEqual(part.source_range, original[i].source_range);
			assert.deepEqual(
				part.words.map((word) => word.reference),
				original[i].words.map((word) => word.reference)
			);
		}
		const aligned = (part, root) =>
			part.words
				.find((word) => word.root === root)
				.english.map(({ start, end }) => part.analysis.english.slice(start, end));
		assert.deepEqual(aligned(reading[0], 'moloden'), ['young']);
		assert.deepEqual(aligned(reading[0], 'mi'), []);
		assert.deepEqual(aligned(reading[1], 'timor'), ['fears']);
		assert.deepEqual(aligned(reading[1], 'ela'), ['She']);
	}
});

test('Workbench inspection reports text links and errors using document coordinates', () => {
	const parts = JSON.parse(inspect_text_json(linkedSentences, false));
	assert.equal(parts.length, 2);
	assert.equal(parts[1].analysis.english, 'Niko works.');
	const counterpart = parts[1].words.find((word) => word.root === 'tara');
	assert.equal(counterpart.reference.name, 'Niko');
	assert.equal(counterpart.reference.sentence, 0);
	const { start, end } = counterpart.reference.target;
	assert.equal(parts[0].analysis.written.slice(start, end), 'Niko');
	const repeated = JSON.parse(inspect_text_json('Na Niko vestel “🙂” na Niko. Tara rabot.', false));
	const repeatedTarget = repeated[1].words[0].reference.target;
	assert.equal(repeatedTarget.start, repeated[0].analysis.written.lastIndexOf('Niko'));
	assert.equal(
		repeated[0].analysis.written.slice(repeatedTarget.start, repeatedTarget.end),
		'Niko'
	);
	assert.throws(() => inspect_text_json('Tara rabot.', false), /needs a preceding sentence/);

	const passage =
		'Mu na Neri per ki ref skrib “📍” ku. Na Vera vedi na Niko. Sal. Ref na Neri vedi tara.';
	const earlier = JSON.parse(inspect_text_json(passage, false));
	for (const [root, sentence, target] of [
		['ref', 0, 'Neri'],
		['tara', 1, 'Niko']
	]) {
		const { reference } = earlier[3].words.find((word) => word.root === root);
		assert.equal(reference.sentence, sentence);
		assert.equal(
			earlier[reference.sentence].analysis.written.slice(
				reference.target.start,
				reference.target.end
			),
			target
		);
	}

	const quoted = '  Mi gov “Hi! 🙂”.\n  Mi viv.  ';
	const sentences = JSON.parse(inspect_text_json(quoted, false));
	assert.deepEqual(
		sentences.map(({ source_range }) => quoted.slice(source_range.start, source_range.end)),
		['Mi gov “Hi! 🙂”.', 'Mi viv.']
	);

	const input = 'Mi gov “Hi! 🙂”. Mi zorf.';
	assert.throws(
		() => inspect_text_json(input, false),
		(error) => {
			const { range } = JSON.parse(String(error));
			assert.equal(input.slice(range.start, range.end), 'zorf');
			return true;
		}
	);
});

test('Analyzer diagnostics explain the error and keep the original input range', () => {
	const source = 'Mi gov “🙂”. Mi ne amori tu va mi.';
	assert.throws(
		() => inspect_text_json(source, false),
		(error) => {
			const { detail, range, guidance } = JSON.parse(String(error));
			assert.equal(source.slice(range.start, range.end), 'mi');
			assert.equal(detail, 'Expected Proposition; found Entity.');
			assert.equal(guidance.title, 'Complete the clause');
			assert.match(guidance.help, /va joins two clauses/);
			assert.equal(analyze(guidance.examples[0]).english, 'I am alive.');
			return true;
		}
	);
	const conflict = 'Mi gov “🙂”. Mi ne amori tu va ki tu mov va mi amori tu ku.';
	assert.throws(
		() => inspect_text_json(conflict, false),
		(error) => {
			const { guidance, related } = JSON.parse(String(error));
			assert.equal(guidance.title, 'Conflicting claims');
			assert.deepEqual(
				related.map(({ start, end }) => conflict.slice(start, end)),
				['Mi ne amori tu', 'mi amori tu']
			);
			assert.deepEqual(guidance.examples, []);
			return true;
		}
	);
});

for (const lesson of lessons) {
	test(`${lesson.title} examples and generated exercises work in both forms`, () => {
		for (const root of lesson.vocabulary) {
			assert.ok(Object.hasOwn(dictionary, root), `missing vocabulary entry ${root}`);
		}
		const sources = new Set(lesson.sentences);
		assert.equal(sources.size, lesson.sentences.length, 'duplicate generated sentence');
		for (const source of [...lesson.examples, ...sources]) {
			const analysis = analyze(source);
			assert.deepEqual(analyze(analysis.written), analysis, source);
			assert.deepEqual(analyze(analysis.pronunciation, true), analysis, source);
		}
		const firstRound = new Set();
		const modes = new Set();
		for (let cursor = 0; cursor < exercisesPerLesson; cursor++) {
			const exercise = exerciseAt(lesson, cursor, analyze);
			assert.ok(
				!firstRound.has(exercise.expected.written),
				'an exercise repeats before completion'
			);
			firstRound.add(exercise.expected.written);
			modes.add(exercise.mode);
			if (exercise.mode !== 'write') {
				assert.equal(new Set(exercise.choices).size, 3);
				assert.ok(exercise.choices.includes(exercise.expected.english));
			}
		}
		assert.deepEqual(modes, new Set(['write', 'read', 'phonemes']));
	});
}
