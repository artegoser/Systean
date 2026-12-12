export const simpleQuestion = 'Kes tu audi mi?';
export const simpleNegation = 'Mi ne vedi tu.';
export const simpleFeeling = 'Mi ne amori tu.';
export const scopeExample = 'Ki mi vedi tu zo tu audi mi ku va mi viv.';
export const messageVerb = 'vestel';
export const quotedMessage = `Na Vera-Petrova ${messageVerb} “Я у входа 3.” na Lev-Sokolov.`;
export const linkedSentences = 'Na Vera vedi na Niko. Tara rabot.';

export const sampleSentences = [
	{ label: 'Question', source: simpleQuestion },
	{ label: 'Negation', source: simpleNegation },
	{ label: 'Feeling', source: simpleFeeling },
	{ label: 'Scope', source: scopeExample },
	{ label: 'References', source: linkedSentences },
	{ label: 'Translation styles', source: 'Na Vera jensina va moloden mi. Ela timor kota.' }
];

/**
 * @param {string} source
 * @returns {`/analyzer?text=${string}`}
 */
export function analyzerLink(source) {
	return `/analyzer?text=${encodeURIComponent(source)}`;
}
