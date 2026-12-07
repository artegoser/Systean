<script lang="ts">
	import OperandArrows from '$lib/components/OperandArrows.svelte';
	import type { Inspection } from '$lib/types';

	interface Selection {
		primary: number;
		linked: number[];
	}

	interface Piece {
		start: number;
		end: number;
		before: string;
		text: string;
		selection: Selection;
		matches: number[];
	}

	let {
		result,
		previousSentence,
		onReference
	}: {
		result: Inspection;
		previousSentence: number;
		onReference: (sentence: number) => void;
	} = $props();

	let hovered = $state<Selection | null>(null);
	let focused = $state<Selection | null>(null);
	let pinned = $state<Selection | null>(null);
	let sourceLine = $state<HTMLParagraphElement>();
	let englishLine = $state<HTMLParagraphElement>();

	const alignment = $derived.by(() => {
		const { english } = result.analysis;
		const groups = new Map<string, { start: number; end: number; linked: number[] }>();
		for (const [index, token] of result.words.entries()) {
			for (const { start, end } of token.english) {
				const key = `${start}:${end}`;
				const group = groups.get(key);
				if (group) group.linked.push(index);
				else groups.set(key, { start, end, linked: [index] });
			}
		}

		const ordered: { start: number; end: number; linked: number[] }[] = [];
		for (const group of [...groups.values()].sort((a, b) => a.start - b.start)) {
			const previous = ordered.at(-1);
			if (
				previous &&
				!english.slice(previous.end, group.start).trim() &&
				previous.linked.length === group.linked.length &&
				previous.linked.every((word, index) => word === group.linked[index])
			) {
				previous.end = group.end;
			} else {
				ordered.push(group);
			}
		}
		const sourceLinks = result.words.map((_, index) => new Set([index]));
		for (const { linked } of ordered) {
			for (const index of linked) {
				for (const match of linked) sourceLinks[index].add(match);
			}
		}
		const englishParts: Piece[] = ordered.map(({ start, end, linked }, index) => ({
			start,
			end,
			before: english.slice(ordered[index - 1]?.end ?? 0, start),
			text: english.slice(start, end),
			matches: linked,
			selection: {
				primary: linked.find((word) => result.words[word].root === null) ?? linked[0],
				linked
			}
		}));
		return {
			englishParts,
			sourceWords: sourceLinks.map((linked, primary) => ({ primary, linked: [...linked] }))
		};
	});
	const englishParts = $derived(alignment.englishParts);
	const sourceParts: Piece[] = $derived(
		result.words.map(({ written: { start, end }, surface }, index) => ({
			start,
			end,
			before: result.analysis.written.slice(result.words[index - 1]?.written.end ?? 0, start),
			text: surface,
			selection: alignment.sourceWords[index],
			matches: [index]
		}))
	);

	const firstPredicate = $derived(result.words.findIndex((word) => word.kind === 'Proposition'));
	const firstReference = $derived(result.words.findIndex((word) => word.reference));
	const initialWord = $derived(firstReference >= 0 ? firstReference : Math.max(firstPredicate, 0));
	const active = $derived(hovered ?? focused ?? pinned ?? alignment.sourceWords[initialWord]);
	const word = $derived(result.words[active.primary]);
	const hasOperators = $derived(result.words.some((piece) => piece.operands));
	const operator = $derived(word?.operands ? word.written.start : null);
	const firstOperand = $derived(new Set(word?.operands?.[0]));
	const secondOperand = $derived(new Set(word?.operands?.[1]));
	const context = $derived(
		englishParts.reduce((text, part, index) => {
			if (!part.matches.includes(active.primary)) return text;
			const between = joins(englishParts[index - 1], part, { linked: [active.primary] })
				? part.before
				: ' … ';
			return text ? text + between + part.text : part.text;
		}, '')
	);

	function matches(piece: Piece | undefined, selection: Pick<Selection, 'linked'> | null) {
		return piece?.matches.some((index) => selection?.linked.includes(index)) ?? false;
	}

	function highlight(piece: Piece | undefined) {
		if (!piece) return '';
		if (matches(piece, active)) return 'active';
		if (piece.matches.some((index) => firstOperand.has(index))) return 'operand-first';
		if (piece.matches.some((index) => secondOperand.has(index))) return 'operand-second';
		return '';
	}

	function joins(
		left: Piece | undefined,
		right: Piece | undefined,
		selection: Pick<Selection, 'linked'> | null
	) {
		return right && !right.before.trim() && matches(left, selection) && matches(right, selection);
	}

	function interaction(selection: Selection) {
		return {
			onpointerenter: (event: PointerEvent) => {
				if (event.pointerType !== 'touch') hovered = selection;
			},
			onpointerleave: () => (hovered = null),
			onfocus: () => (focused = selection),
			onblur: () => (focused = null),
			onclick: () => {
				pinned = pinned?.primary === selection.primary ? null : selection;
			},
			onkeydown: (event: KeyboardEvent) => {
				if (event.key === 'Escape') pinned = null;
			}
		};
	}
</script>

{#snippet words(parts: Piece[], text: string)}
	{#each parts as piece, index (piece.start)}
		{@const previous = parts[index - 1]}
		{@const next = parts[index + 1]}
		{@const color = highlight(piece)}
		{@const joinedBefore = color && !piece.before.trim() && color === highlight(previous)}
		{@const joinedAfter = color && next && !next.before.trim() && color === highlight(next)}
		{@const pressedBefore = joins(previous, piece, pinned)}
		{#if piece.before}
			<span class={['analysis-gap', joinedBefore ? color : '', { pressed: pressedBefore }]}
				>{piece.before}</span
			>
		{/if}<button
			type="button"
			class={[
				'analysis-token',
				color,
				{
					'join-before': joinedBefore,
					'join-after': joinedAfter,
					'pressed-before': pressedBefore,
					'pressed-after': joins(piece, next, pinned)
				}
			]}
			aria-pressed={matches(piece, pinned)}
			aria-controls="word-inspector"
			{...interaction(piece.selection)}>{piece.text}</button
		>
	{/each}{text.slice(parts.at(-1)?.end ?? 0)}
{/snippet}

<div class="analysis-grid">
	<section class="analysis-main" aria-label="Sentence and translation">
		<div class="analysis-line">
			<h2 class="field-label">Systean</h2>
			<div class={['aligned-line', { 'with-operands': hasOperators }]}>
				<p class="token-line" bind:this={sourceLine}>
					{@render words(sourceParts, result.analysis.written)}
				</p>
				<OperandArrows line={sourceLine} {operator} />
			</div>
		</div>
		<div class="analysis-line">
			<h2 class="field-label">English</h2>
			<div class={['aligned-line', { 'with-operands': hasOperators }]}>
				<p class="english-line" bind:this={englishLine}>
					{@render words(englishParts, result.analysis.english)}
				</p>
				<OperandArrows line={englishLine} {operator} />
			</div>
		</div>
		<p class="help analysis-hint">Select a word in either line to inspect it.</p>
	</section>

	{#if word}
		<aside class="word-inspector" id="word-inspector" aria-label="Word inspector">
			<div class="word-heading">
				<div>
					<h2>{word.surface}</h2>
					{#if word.pronunciation}<p class="phonemes">/{word.pronunciation}/</p>{/if}
				</div>
				<div class="word-actions">
					{#if pinned}
						<button class="chip" type="button" onclick={() => (pinned = null)}>Unpin</button>
					{/if}
					{#if word.root}
						<a class="subtle-link" href={'/dictionary?word=' + encodeURIComponent(word.root)}>
							Dictionary
						</a>
					{/if}
				</div>
			</div>
			<div class="word-section" aria-live={focused !== null ? 'polite' : 'off'}>
				<h3 class="field-label">Meaning</h3>
				<p>
					<strong>{word.gloss}</strong>{#if word.root && word.root !== word.surface.toLowerCase()}
						<span class="help"> · Root {word.root}</span>
					{/if}
				</p>
				<p class="help">{word.definition}</p>
			</div>
			<div class="word-section">
				<h3 class="field-label">In this sentence</h3>
				{#if context}<p>{context}</p>{/if}
				<p class="help">{word.role}</p>
				{#if word.reference}
					<a
						class="subtle-link"
						href={`#sentence-${previousSentence}`}
						onclick={() => onReference(previousSentence)}
					>
						Previous sentence{word.reference.name ? ` · ${word.reference.name}` : ''}
					</a>
				{/if}
			</div>
			{#if word.morphology.length > 1 || word.syllables.length || word.letters.length}
				<div class="word-section">
					<h3 class="field-label">Form and sounds</h3>
					{#if word.morphology.length > 1}
						<p>{word.morphology.join(' + ')}</p>
					{/if}
					{#if word.syllables.length}
						<p class="help">
							Syllables {#each word.syllables as syllable, index (index)}{index
									? ' · '
									: ' '}{#if syllable.stressed}<strong>{syllable.spelling}</strong
									>{:else}{syllable.spelling}{/if}{/each}
						</p>
					{/if}
					{#if word.letters.length}
						<ul class="sound-list" aria-label="Letters and sounds">
							{#each word.letters as letter, index (index)}
								<li aria-label={`${letter.symbol}, ${letter._type}, /${letter.pronunciation}/`}>
									<strong>{letter.symbol}</strong>
									<span class="phonemes">/{letter.pronunciation}/</span>
								</li>
							{/each}
						</ul>
					{/if}
				</div>
			{/if}
		</aside>
	{/if}

	<section class="analysis-details" aria-label="Pronunciation and formal meaning">
		<div class="pronunciation-line">
			<h2 class="field-label">Pronunciation</h2>
			<p class="phonemes">{result.analysis.reading ?? `/${result.analysis.pronunciation}/`}</p>
			{#if result.analysis.reading}
				<details>
					<summary>Exact phoneme spelling</summary>
					<p class="phonemes">/{result.analysis.pronunciation}/</p>
				</details>
			{/if}
		</div>
		<details>
			<summary>Formal meaning</summary>
			<pre>{JSON.stringify(result.analysis.meaning, null, 2)}</pre>
		</details>
	</section>
</div>
