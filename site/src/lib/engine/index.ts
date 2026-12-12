import type {
	Alphabet,
	Analysis,
	DictionaryEntry,
	EnglishStyle,
	Inspection,
	TextRange
} from '#lib/types.js';

export interface SysteanEngine {
	alphabet(): Alphabet;
	dictionary(): DictionaryEntry[];
	pronounce(text: string): string;
	analyze(text: string): Analysis;
	hear(phonemes: string): Analysis;
	inspectText(text: string, spoken?: boolean, style?: EnglishStyle): Inspection[];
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
		hear: (phonemes) => JSON.parse(wasm.hear_json(phonemes)) as Analysis,
		inspectText: (text, spoken = false, style = 'exact') => {
			try {
				return JSON.parse(
					wasm.inspect_text_json(text, spoken, style === 'natural')
				) as Inspection[];
			} catch (cause) {
				throw inputError(cause);
			}
		}
	};
}

interface Guidance {
	title: string;
	help: string;
	examples: string[];
}

export class InputError extends Error {
	constructor(
		message: string,
		readonly range: TextRange | null = null,
		readonly guidance: Guidance | null = null,
		readonly detail = message,
		readonly related: TextRange[] = []
	) {
		super(message);
	}
}

function inputError(cause: unknown): InputError {
	const message = cause instanceof Error ? cause.message : String(cause);
	try {
		const problem = JSON.parse(message) as {
			message: string;
			detail?: string;
			range: TextRange | null;
			guidance?: Guidance | null;
			related?: TextRange[];
		};
		if (typeof problem.message === 'string') {
			return new InputError(
				problem.message,
				problem.range,
				problem.guidance,
				problem.detail,
				problem.related
			);
		}
	} catch {
		// Module and platform errors need no source range.
	}
	return new InputError(message);
}
