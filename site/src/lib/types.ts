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
	pronounced_as: string | null;
}

export interface Analysis {
	written: string;
	pronunciation: string;
	english: string;
	meaning: unknown;
}
