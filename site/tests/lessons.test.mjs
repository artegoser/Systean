import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { linkedSentences } from '../src/lib/examples.js';
import { exerciseAt, exercisesPerLesson, lessons } from '../src/lib/lessons.ts';
import {
	analyze_json,
	dictionary_json,
	hear_json,
	inspect_text_json,
	initSync
} from '../src/lib/wasm/pkg/systean_wasm.js';

initSync({
	module: readFileSync(new URL('../src/lib/wasm/pkg/systean_wasm_bg.wasm', import.meta.url))
});

const analyze = (source) => JSON.parse(analyze_json(source));
const dictionary = JSON.parse(dictionary_json());

test('Workbench inspection reports text links and errors using document coordinates', () => {
	const parts = JSON.parse(inspect_text_json(linkedSentences, false));
	assert.equal(parts.length, 2);
	assert.equal(parts[1].analysis.english, 'Niko works.');
	const address = parts[1].words.find((word) => word.root === 'adres');
	assert.deepEqual(address.reference, { sentence: 1, mention: 2, name: 'Niko' });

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
			assert.deepEqual(JSON.parse(hear_json(analysis.pronunciation)), analysis, source);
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
