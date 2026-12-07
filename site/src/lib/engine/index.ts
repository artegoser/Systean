import type { Alphabet, Analysis, DictionaryEntry } from '$lib/types';

export interface SysteanEngine {
	alphabet(): Alphabet;
	dictionary(): DictionaryEntry[];
	pronounce(text: string): string;
	analyze(text: string): Analysis;
	hear(phonemes: string): Analysis;
}

let enginePromise: Promise<SysteanEngine> | undefined;

export function loadEngine(): Promise<SysteanEngine> {
	enginePromise ??= createEngine();
	return enginePromise;
}

async function createEngine(): Promise<SysteanEngine> {
	const wasm = await import('../wasm/pkg/systean_wasm.js');
	await wasm.default();

	return {
		alphabet: () => JSON.parse(wasm.alphabet_json()) as Alphabet,
		dictionary: () => {
			const entries = JSON.parse(wasm.dictionary_json()) as Record<
				string,
				Omit<DictionaryEntry, 'root'>
			>;
			return Object.entries(entries).map(([root, word]) => ({ root, ...word }));
		},
		pronounce: (text) => wasm.pronounce(text),
		analyze: (text) => JSON.parse(wasm.analyze_json(text)) as Analysis,
		hear: (phonemes) => JSON.parse(wasm.hear_json(phonemes)) as Analysis
	};
}
