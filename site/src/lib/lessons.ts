import {
	messageVerb,
	quotedMessage,
	scopeExample,
	simpleFeeling,
	simpleNegation,
	simpleQuestion
} from './examples.js';
import type { Analysis, Inspection } from './types';

interface Lesson {
	id: string;
	title: string;
	rule: string;
	hint: string;
	vocabulary: readonly string[];
	examples: readonly string[];
	sentences: readonly string[];
}

interface Exercise {
	mode: 'write' | 'read' | 'phonemes';
	prompt: string;
	expected: Analysis;
	choices: string[];
}

export const exercisesPerLesson = 8;

export function practiceAnalysis(inspections: Inspection[]): Analysis {
	const parts = inspections.map((part) => part.analysis);
	if (parts.length === 1) return parts[0];
	return {
		written: parts
			.map(({ written }) => (/[.!?]$/.test(written) ? written : `${written}.`))
			.join(' '),
		english: parts.map(({ english }) => english).join(' '),
		pronunciation: parts.map(({ pronunciation }) => pronunciation).join(' du '),
		reading: parts.some(({ reading }) => reading)
			? parts.map(({ reading, pronunciation }) => reading ?? `/${pronunciation}/`).join(' /du/ ')
			: null,
		meaning: parts.map(({ meaning }) => meaning)
	};
}

const people = ['na Vera-Petrova', 'na Niko-Rossi', 'na Alina-Morozova'];
const recipients = ['na Lev-Sokolov', 'na Mila-Rossi', 'na Ana-Orlova'];
const places = ['na Severnaya-Stasion', 'na Aeroport-Nord', 'na Butika-Lipa'];
const services = ['na Aero-Ekspres', 'na Tren-Sed', 'na Nord-Metro'];
const dates = ['6 maio 2027', '18 novem 2027', '29 fevral 2028'];
const instants = ['6 maio 2027 at 8:30', '29 fevral 2028 at 17:15 utu'];
const texts = ['“I am at gate 3.”', '“Meet me at noon.”', '“Я у входа 3.”'];
const counts = ['1', '2', '4', '12', '24'];
const directions = ['vad', 'ven', 'parti'];
const feelings = ['amori', 'afek', 'romat'];
const degrees = ['', ' leto', ' forte', ' vasto'];
function vary(patterns: string[], slots: Record<string, readonly string[]>): string[] {
	return patterns.flatMap((pattern) =>
		Object.entries(slots).reduce(
			(forms, [name, values]) => {
				const slot = `{${name}}`;
				return pattern.includes(slot)
					? forms.flatMap((form) => values.map((value) => form.replaceAll(slot, value)))
					: forms;
			},
			[pattern]
		)
	);
}

const course: readonly Lesson[] = [
	{
		id: 'sentences',
		title: 'First sentences',
		rule: 'Put the first participant before the verb. With vedi and audi, put the person or thing perceived after the verb. A verb such as mov needs just one participant.',
		hint: 'Mi is the speaker and tu is the addressee. Start with whoever sees, hears, or moves.',
		vocabulary: ['mi', 'tu', 'vedi', 'audi', 'mov', 'viv'],
		examples: ['Mi vedi tu.', 'Tu audi mi.'],
		sentences: vary(['mi {verb} tu.', 'tu {verb} mi.', '{person} {action}.'], {
			verb: ['vedi', 'audi', 'mit', 'ajuta'],
			person: ['mi', 'tu'],
			action: ['mov', 'viv', 'rabot']
		})
	},
	{
		id: 'names',
		title: 'Names and messages',
		rule: 'Put na before each name. Use hyphens between the written parts of one name. The message verb takes the sender, the exact message in quotes, and the recipient, in that order.',
		hint: 'Mark both names with na. For a message put the quoted words before the recipient.',
		vocabulary: ['na', messageVerb, 'gov', 'skrib', 'mit'],
		examples: [quotedMessage, 'Na Niko-Rossi mit tu.'],
		sentences: vary(
			[`{person} ${messageVerb} {text} {recipient}.`, '{person} {verb} {recipient}.'],
			{
				person: people,
				text: texts,
				recipient: recipients,
				verb: ['mit', 'audi', 'vedi']
			}
		)
	},
	{
		id: 'questions',
		title: 'Ask a question',
		rule: 'Start a question with kes. Put kesi in each slot you want to ask about within one predicate.',
		hint: 'Keep the usual word order. A question with no kesi asks for yes or no.',
		vocabulary: ['kes', 'mit', 'vedi', 'audi', messageVerb],
		examples: [simpleQuestion, 'Kes na Vera-Petrova mit kesi?'],
		sentences: vary(
			['kes {person} {verb} {other}?', 'kes {person} {verb} kesi?', 'kes kesi {verb} {other}?'],
			{ person: ['tu', ...people], verb: ['mit', 'vedi', 'audi'], other: ['mi', ...recipients] }
		)
	},
	{
		id: 'negation',
		title: 'Negation and scope',
		rule: 'Put ne before the verb to deny a single claim. Use ne ki … ku to deny an entire group. Va (and) binds more tightly than zo (or). Grouping gives you control over what each operator applies to.',
		hint: 'Check whether “not” applies to one verb or to the whole statement. Use ki and ku around a joined claim.',
		vocabulary: ['ne', 'va', 'zo'],
		examples: [simpleNegation, scopeExample],
		sentences: vary(
			[
				'{person} ne {verb} {recipient}.',
				'ne ki {person} {verb} {recipient} va tu viv ku.',
				'ki {person} {verb} {recipient} zo tu viv ku va mi mov.',
				'{person} {verb} {recipient} zo ki tu viv va mi mov ku.'
			],
			{ person: ['mi', ...people], verb: ['mit', 'vedi', 'audi'], recipient: recipients }
		)
	},
	{
		id: 'numbers',
		title: 'Numbers and quantities',
		rule: 'Use digits in writing or spell the number with place markers. Dek uno dva gives one ten and two ones, or twelve. Dot introduces decimal digits. A unit follows its amount. A seat count is a whole number.',
		hint: 'Use an exact integer for people. Use digits and a decimal point for fractional measurements.',
		vocabulary: ['reserva', 'bilet', 'rov', 'metr', 'litro', 'gram'],
		examples: ['12 metr', 'Na Vera-Petrova reserva dek uno dva na Aero-Ekspres.'],
		sentences: vary(
			[
				'{amount} {unit}',
				'{person} reserva {count} {service}.',
				'rov {count} ki ref bilet va ref in {place} ku.'
			],
			{
				amount: ['1', '2.5', '12', '450', '2048'],
				unit: ['metr', 'litro', 'gram'],
				person: people,
				count: counts,
				service: services,
				place: places
			}
		)
	},
	{
		id: 'travel',
		title: 'Getting around',
		rule: 'Use vad for heading somewhere, ven for arriving, and parti for leaving. Start with da to give an instruction or me to make a request. An explicit date or time follows aro.',
		hint: 'Choose the verb for the direction of travel. Put the destination or point of departure after it and the time after aro.',
		vocabulary: ['vad', 'ven', 'parti', 'jdi', 'da', 'me', 'aro', 'stasion'],
		examples: [
			'Me tu reserva 2 na Aero-Ekspres aro 29 fevral 2028!',
			'Da tu parti na Severnaya-Stasion!'
		],
		sentences: vary(
			[
				'{request} tu {action} {place}!',
				'{request} tu jdi {service}!',
				'{person} {action} {place} aro {date}.',
				'me tu reserva {count} {service} aro {date}!'
			],
			{
				request: ['me', 'da'],
				action: directions,
				place: places,
				person: people,
				date: dates,
				count: counts,
				service: services
			}
		)
	},
	{
		id: 'errands',
		title: 'Food and errands',
		rule: 'Kupi gives the buyer and the purchase. Pagi gives the person paying and what they pay for. Use words such as hleb and voda directly for the substance. To specify a particular shop or brand by name, use na.',
		hint: 'The person comes before the verb and the item or substance follows it.',
		vocabulary: ['kupi', 'pagi', 'hleb', 'voda', 'nuz', 'edi', 'bibe', 'apteka', 'butika'],
		examples: ['Mi kupi hleb va tu bibe voda.', 'Na Lipa apteka va mi vad na Lipa.'],
		sentences: vary(
			[
				'{person} {action} {goods}.',
				'{person} nuz {goods} va {recipient} kupi {goods}.',
				'{person} edi hleb va {recipient} bibe voda.',
				'kes {person} {action} {goods}?'
			],
			{
				person: ['mi', ...people],
				action: ['kupi', 'pagi', 'nuz'],
				goods: ['hleb', 'voda'],
				recipient: recipients
			}
		)
	},
	{
		id: 'feelings',
		title: 'Feelings and degree',
		rule: 'Choose the feeling first. Leave the degree open or put it last. Use leto for mild, moder for moderate, forte for strong, or vasto for intense. With ne, omitting the degree denies the feeling at any strength.',
		hint: 'Put the person feeling it first, then the feeling, its target, and any degree you want to state.',
		vocabulary: ['amori', 'afek', 'romat', 'leto', 'moder', 'forte', 'vasto'],
		examples: [simpleFeeling, 'Mi romat tu forte.'],
		sentences: vary(
			['{person} {feeling} {target}{degree}.', '{person} ne {feeling} {target}{degree}.'],
			{
				person: ['mi', ...people],
				feeling: feelings,
				target: ['tu', ...recipients],
				degree: degrees
			}
		)
	},
	{
		id: 'appointments',
		title: 'Times and appointments',
		rule: 'Use pre for the past and pos for the future. Use aro to give a day or a time window. After at, a clock time uses the speaker’s local time unless they specify a zone.',
		hint: 'Write dates as day, month, year. Use til for a time window, utu for UTC, and aro kesi to ask when.',
		vocabulary: ['pre', 'pos', 'aro', 'yeri', 'odi', 'doman', 'preyeri', 'posdoman'],
		examples: [
			'Kes tu mit na Mila-Rossi aro kesi?',
			'Pre mi mit tu.',
			'Mi mit tu aro doman at 8:30.',
			'Na Alina-Morozova rabot aro 6 maio 2027 at 9:00 til 11:00.'
		],
		sentences: vary(
			[
				'kes {person} mit {recipient} aro kesi?',
				'{tense} {person} mit {recipient}.',
				'{person} mit {recipient} aro {time}.',
				`{person} ${messageVerb} {text} {recipient} aro {time}.`,
				'ki {person} mit {recipient} va {person} rabot ku aro {time}.'
			],
			{
				person: ['tu', ...people],
				recipient: recipients,
				time: [...dates, ...instants, 'yeri', 'odi', 'doman', 'di -3', 'di +4'],
				tense: ['pre', 'pos'],
				text: texts
			}
		)
	},
	{
		id: 'coordination',
		title: 'Plans and corrections',
		rule: 'Imp joins a condition to its consequence. Start with kor to correct the preceding statement. Keep names, dates, and quoted messages in their original slots when combining clauses.',
		hint: 'For a conditional, write the condition first. For a correction, put kor before the replacement statement.',
		vocabulary: ['imp', 'kor', 'reserva', messageVerb, 'aro'],
		examples: [
			`Na Lev-Sokolov ven na Aeroport-Nord imp mi ${messageVerb} “Ready” na Vera-Petrova.`,
			'Na Niko-Rossi reserva 3 na Aero-Ekspres aro 29 fevral 2028. Kor na Niko-Rossi reserva 12 na Aero-Ekspres aro 29 fevral 2028.'
		],
		sentences: vary(
			[
				'{person} reserva 3 {service} aro {date}. Kor {person} reserva {count} {service} aro {date}.',
				`ki {person} ven {place} aro {date} ku imp mi ${messageVerb} {text} {recipient}.`,
				'ne ki {person} reserva {count} {service} zo {recipient} parti {place} ku.'
			],
			{
				person: people,
				count: counts,
				service: services,
				date: dates,
				place: places,
				text: texts,
				recipient: recipients
			}
		)
	}
];

export const lessons = course.map((lesson) => {
	const examples = new Set(lesson.examples.map((source) => source.toLowerCase()));
	return {
		...lesson,
		sentences: lesson.sentences.filter((source) => !examples.has(source.toLowerCase()))
	};
});

export function exerciseAt(
	lesson: Lesson,
	cursor: number,
	analyze: (source: string) => Analysis
): Exercise {
	const { sentences } = lesson;
	// Alternate the early, middle, and late parts of the bank to mix its sentence patterns.
	const lane = cursor % 3;
	const offset = Math.floor(cursor / 3);
	const start = Math.floor((lane * sentences.length) / 3);
	const length = Math.floor(((lane + 1) * sentences.length) / 3) - start;
	const index = start + (offset % length);
	const expected = analyze(sentences[index]);
	const mode = cursor % 5 === 4 ? 'phonemes' : cursor % 3 === 1 ? 'read' : 'write';
	if (mode === 'write') return { mode, prompt: expected.english, expected, choices: [] };

	const alternatives: string[] = [];
	for (let step = 1; step < sentences.length && alternatives.length < 2; step++) {
		const { english } = analyze(sentences[(index + step) % sentences.length]);
		if (english !== expected.english && !alternatives.includes(english)) alternatives.push(english);
	}
	alternatives.splice(cursor % (alternatives.length + 1), 0, expected.english);
	return {
		mode,
		prompt:
			mode === 'read' ? expected.written : (expected.reading ?? `/${expected.pronunciation}/`),
		expected,
		choices: alternatives
	};
}
