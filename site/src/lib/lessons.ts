interface Lesson {
	id: string;
	title: string;
	summary: string;
	examples: { source: string; english: string }[];
	prompt: string;
	answer: string;
	hint: string;
}

export const lessons: Lesson[] = [
	{
		id: 'first-sentences',
		title: 'Build a sentence',
		summary:
			'Put the first participant before the verb. With vedi, the first participant sees and the second is seen. Mi is the speaker and tu is the person being addressed.',
		examples: [
			{ source: 'Mi vedi tu.', english: 'I see you.' },
			{ source: 'Tu audi mi.', english: 'You hear me.' }
		],
		prompt: 'Write “You see me.”',
		answer: 'Tu vedi mi.',
		hint: 'Start with tu, the person who sees.'
	},
	{
		id: 'questions',
		title: 'Ask a question',
		summary:
			'Start with ke and keep the usual word order. Replace one argument with kesi to ask what goes in that position.',
		examples: [
			{ source: 'Ke tu audi mi?', english: 'Do you hear me?' },
			{ source: 'Ke tu vedi kesi?', english: 'Who or what do you see?' }
		],
		prompt: 'Write “Do you see me?”',
		answer: 'Ke tu vedi mi?',
		hint: 'Keep “You see me” in the same order after ke.'
	},
	{
		id: 'negation',
		title: 'Negate a statement',
		summary:
			'Place ne before the verb in a simple clause. Use ki and ku to mark the whole group when negation applies to a joined statement.',
		examples: [
			{ source: 'Mi ne vedi tu.', english: 'I do not see you.' },
			{ source: 'Tu ne audi mi.', english: 'You do not hear me.' }
		],
		prompt: 'Write “I do not hear you.”',
		answer: 'Mi ne audi tu.',
		hint: 'Use audi for hear.'
	},
	{
		id: 'names-and-quotes',
		title: 'Name and quote',
		summary:
			'Introduce a name with na. Join written name parts with a hyphen. Put quoted text in quotation marks so its contents are kept exactly.',
		examples: [
			{ source: 'Na Artemi-Ivanov vedi na Mari.', english: 'Artemi Ivanov sees Mari.' },
			{ source: 'Mi gov “hello”.', english: 'I say “hello”.' }
		],
		prompt: 'Write “Mari sees you.”',
		answer: 'Na Mari vedi tu.',
		hint: 'Put na before Mari.'
	},
	{
		id: 'feelings',
		title: 'Describe a feeling',
		summary:
			'Amori expresses lasting attachment. Romat expresses romantic attraction. Choose the feeling, who it is directed at, and how strong it is. Leto is mild, forte is strong, and vasto is intense.',
		examples: [
			{ source: 'Mi amori tu forte.', english: 'I feel a strong lasting attachment to you.' },
			{ source: 'Mi romat tu forte.', english: 'I feel a strong romantic attraction to you.' }
		],
		prompt: 'Write “I feel an intense lasting attachment to you.”',
		answer: 'Mi amori tu vasto.',
		hint: 'Choose amori for lasting attachment and vasto for intense.'
	},
	{
		id: 'scope',
		title: 'Group ideas',
		summary:
			'Va means and. Zo means or. Va binds more closely, and ki … ku can group a different part. Compare which two statements are grouped in each example.',
		examples: [
			{
				source: 'Mi vedi tu zo tu audi mi va mi viv.',
				english: 'I see you or (you hear me and I am alive).'
			},
			{
				source: 'Ki mi vedi tu zo tu audi mi ku va mi viv.',
				english: '(I see you or you hear me) and I am alive.'
			}
		],
		prompt: 'Join “I see you” and “You hear me.”',
		answer: 'Mi vedi tu va tu audi mi.',
		hint: 'Put va between the two complete clauses.'
	}
];

export const sampleSentences = [
	{ label: 'Question', source: lessons[1].examples[0].source },
	{ label: 'Negation', source: lessons[2].examples[0].source },
	{ label: 'Feeling', source: lessons[4].examples[0].source },
	{ label: 'Scope', source: lessons[5].examples[1].source }
];
