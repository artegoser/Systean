<script lang="ts">
	import { resolve } from '$app/paths';
	import ConnectionArrows from '#lib/components/ConnectionArrows.svelte';
	import type { EnglishStyle, Inspection } from '#lib/types.js';

	interface Selection {
		primary: number;
		linked: number[];
	}
	type Line = 'source' | 'english';
	type InspectedWord = Selection & { line: Line; start: number };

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
		sentences,
		sentenceIndex,
		englishStyle = $bindable(),
		onReference
	}: {
		result: Inspection;
		sentences: readonly Inspection[];
		sentenceIndex: number;
		englishStyle: EnglishStyle;
		onReference: (sentence: number) => void;
	} = $props();

	let hovered = $state<InspectedWord | null>(null);
	let focused = $state<InspectedWord | null>(null);
	let pinned = $state<InspectedWord | null>(null);
	let sourceLine = $state<HTMLDivElement>();
	let englishLine = $state<HTMLDivElement>();

	const alignment = $derived.by(() => {
		const { english } = result.analysis;
		const groups: Record<string, { start: number; end: number; linked: number[] }> = {};
		for (const [index, token] of result.words.entries()) {
			for (const { start, end } of token.english) {
				const key = `${start}:${end}`;
				const group = groups[key];
				if (group) group.linked.push(index);
				else groups[key] = { start, end, linked: [index] };
			}
		}

		const ordered: { start: number; end: number; linked: number[] }[] = [];
		for (const group of Object.values(groups).sort((a, b) => a.start - b.start)) {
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
	const inspected = $derived(hovered ?? focused ?? pinned);
	const active = $derived(inspected ?? alignment.sourceWords[initialWord]);
	const word = $derived(result.words[active.primary]);
	const hasOperands = $derived(result.words.some((piece) => piece.operands));
	const operandAnchor = $derived(inspected && word?.operands ? word.written.start : null);
	const reference = $derived(word?.reference);
	const preview = $derived(reference ?? result.words[firstReference]?.reference);
	const targetSentence = $derived(
		preview ? sentences[preview.sentence]?.analysis.written : undefined
	);
	const targetLabel = $derived(
		preview?.sentence === sentenceIndex - 1 ? 'Previous sentence' : 'Earlier sentence'
	);
	const sourceAnchor = $derived(
		reference
			? `${word.written.start}:${reference.sentence}:${reference.target.start}:${reference.target.end}:${targetSentence}`
			: operandAnchor
	);
	const englishAnchor = $derived(
		operandAnchor === null ? null : `${operandAnchor}:${result.analysis.english}`
	);
	const sourceOrigin = $derived(
		inspected?.line === 'source' ? inspected.start : word?.written.start
	);
	const englishOrigin = $derived.by(() => {
		const selection = inspected;
		if (selection?.line !== 'english') return;
		return englishParts.find(
			(part) => part.start === selection.start && part.matches.includes(selection.primary)
		)?.start;
	});
	const operandsByWord = $derived.by(() => {
		const byWord: (number | undefined)[] = [];
		if (operandAnchor !== null) {
			word.operands?.forEach((words, index) => {
				for (const wordIndex of words) byWord[wordIndex] = index;
			});
		}
		return byWord;
	});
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

	function highlight(piece: Piece | undefined): 'active' | number | undefined {
		if (!piece) return;
		if (matches(piece, active)) return 'active';
		for (const index of piece.matches) {
			const operand = operandsByWord[index];
			if (operand !== undefined) return operand;
		}
	}

	function joins(
		left: Piece | undefined,
		right: Piece | undefined,
		selection: Pick<Selection, 'linked'> | null
	) {
		return right && !right.before.trim() && matches(left, selection) && matches(right, selection);
	}

	function interaction(piece: Piece, line: Line) {
		const selection = { ...piece.selection, line, start: piece.start };
		return {
			onpointerenter: (event: PointerEvent) => {
				if (event.pointerType !== 'touch') hovered = selection;
			},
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

{#snippet words(parts: Piece[], text: string, line: Line)}
	<span role="group">
		{#each parts as piece, index (piece.start)}
			{@const previous = parts[index - 1]}
			{@const next = parts[index + 1]}
			{@const color = highlight(piece)}
			{@const operand = typeof color === 'number' ? color : undefined}
			{@const joinedBefore =
				color !== undefined && !piece.before.trim() && color === highlight(previous)}
			{@const joinedAfter =
				color !== undefined && next && !next.before.trim() && color === highlight(next)}
			{@const pressedBefore = joins(previous, piece, pinned)}
			{#if piece.before}
				<span
					class={[
						'analysis-gap',
						{
							space: !piece.before.trim(),
							active: joinedBefore && color === 'active',
							pressed: pressedBefore
						}
					]}
					data-operand={joinedBefore ? operand : undefined}
				>
					{piece.before}
				</span>
			{/if}<button
				type="button"
				class={[
					'analysis-token',
					{
						active: color === 'active',
						'join-before': joinedBefore,
						'join-after': joinedAfter,
						'pressed-before': pressedBefore,
						'pressed-after': joins(piece, next, pinned)
					}
				]}
				data-start={piece.start}
				data-operand={operand}
				aria-pressed={matches(piece, pinned)}
				aria-controls="word-inspector"
				{...interaction(piece, line)}
			>
				{piece.text}
			</button>
		{/each}{text.slice(parts.at(-1)?.end ?? 0)}
	</span>
{/snippet}

<div class="analysis-grid">
	<section
		class="analysis-main"
		aria-label="Sentence and translation"
		onpointerleave={() => (hovered = null)}
	>
		<div class="analysis-line">
			<h2 class="field-label">Systean</h2>
			<div class={['aligned-line', { 'with-operands': hasOperands }]} bind:this={sourceLine}>
				{#if targetSentence && preview}
					<div class="reference-preview">
						<a
							class="subtle-link"
							href={`#sentence-${preview.sentence + 1}`}
							aria-label={preview.name ? `${targetLabel} · ${preview.name}` : undefined}
							onclick={() => onReference(preview.sentence)}
						>
							{targetLabel}
						</a>
						<p>
							{#if reference}
								{targetSentence.slice(0, reference.target.start)}<mark>
									{targetSentence.slice(reference.target.start, reference.target.end)}
								</mark>{targetSentence.slice(reference.target.end)}
							{:else}
								{targetSentence}
							{/if}
						</p>
					</div>
				{/if}
				<p class="token-line">
					{@render words(sourceParts, result.analysis.written, 'source')}
				</p>
				<ConnectionArrows
					host={sourceLine}
					anchor={sourceAnchor}
					originStart={sourceOrigin}
					reference={Boolean(reference)}
				/>
			</div>
		</div>
		<div class="analysis-line">
			<div class="translation-heading">
				<h2 class="field-label">English</h2>
				<fieldset class="translation-style">
					<legend class="sr-only">English translation style</legend>
					<label title="Keep names, judgments and quantities explicit">
						<input type="radio" name="english-style" value="exact" bind:group={englishStyle} />
						Exact
					</label>
					<label title="Use pronouns and shorter phrasing for reading">
						<input type="radio" name="english-style" value="natural" bind:group={englishStyle} />
						Natural
					</label>
				</fieldset>
			</div>
			<div class={['aligned-line', { 'with-operands': hasOperands }]} bind:this={englishLine}>
				<p class="english-line" aria-live="polite" aria-atomic="true">
					{@render words(englishParts, result.analysis.english, 'english')}
				</p>
				<ConnectionArrows host={englishLine} anchor={englishAnchor} originStart={englishOrigin} />
			</div>
		</div>
		<p class="help analysis-hint">Select a word in either line to inspect it.</p>
	</section>

	{#if word}
		<aside class="word-inspector" id="word-inspector" aria-label="Word inspector">
			<div class="word-heading">
				{#key active.primary}
					<div class="word-identity" class:previewing={inspected !== null}>
						<h2>{word.surface}</h2>
						{#if word.pronunciation}<p class="phonemes">/{word.pronunciation}/</p>{/if}
					</div>
				{/key}
				<div class="word-actions">
					{#if pinned}
						<button class="chip" type="button" onclick={() => (pinned = null)}>Unpin</button>
					{/if}
					{#if word.root}
						<a
							class="subtle-link"
							href={resolve(`/dictionary?word=${encodeURIComponent(word.root)}`)}
						>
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
									: ' '}{#if syllable.stressed}<strong>
										{syllable.spelling}
									</strong>{:else}{syllable.spelling}{/if}{/each}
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
