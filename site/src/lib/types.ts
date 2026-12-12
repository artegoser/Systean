export interface Letter {
	symbol: string;
	pronunciation: string;
	_type: 'vowel' | 'consonant';
}

export interface Alphabet {
	letters: Letter[];
}

export interface DictionaryEntry {
	root: string;
	gloss: string;
	definition: string;
	result: string;
	takes: string[];
	optional_last?: boolean;
	action_link?: boolean;
}

export type EnglishStyle = 'exact' | 'natural';

export interface Analysis {
	written: string;
	pronunciation: string;
	reading: string | null;
	english: string;
	meaning: unknown;
}

export interface TextRange {
	start: number;
	end: number;
}

export interface TextReference {
	name: string | null;
	sentence: number;
	target: TextRange;
}

export interface InspectedWord {
	surface: string;
	written: TextRange;
	english: TextRange[];
	root: string | null;
	gloss: string;
	definition: string;
	role: string;
	kind: string | null;
	morphology: string[];
	letters: Letter[];
	syllables: { spelling: string; stressed: boolean }[];
	pronunciation: string | null;
	reference: TextReference | null;
	operands: number[][] | null;
}

export interface Inspection {
	analysis: Analysis;
	words: InspectedWord[];
	source_range: TextRange | null;
}
