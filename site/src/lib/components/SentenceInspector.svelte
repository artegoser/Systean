<script lang="ts">
	import type { Inspection } from '$lib/types';

	interface Selection {
		primary: number;
		linked: number[];
	}

	let {
		result,
		inspectorId,
		onReference
	}: {
		result: Inspection;
		inspectorId: string;
		onReference: (sentence: number) => void;
	} = $props();
	let hovered = $state<Selection | null>(null);
	let focused = $state<Selection | null>(null);
	let pinned = $state<Selection | null>(null);
	const firstPredicate = $derived(result.words.findIndex((word) => word.kind === 'Proposition'));
	const firstReference = $derived(result.words.findIndex((word) => word.reference));
	const initialWord = $derived(firstReference >= 0 ? firstReference : Math.max(firstPredicate, 0));
	const active = $derived(hovered ?? focused ?? pinned ?? sourceWord(initialWord));
	const word = $derived(result.words[active.primary]);
	const englishParts = $derived.by(() => {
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
		const ordered = Object.values(groups).sort((a, b) => a.start - b.start);
		return ordered.map(({ start, end, linked }, index) => ({
			start,
			end,
			before: english.slice(ordered[index - 1]?.end ?? 0, start),
			text: english.slice(start, end),
			selection: {
				primary: linked.find((word) => result.words[word].root === null) ?? linked[0],
				linked
			}
		}));
	});
	const context = $derived(
		englishParts
			.filter((part) => part.selection.linked.includes(active.primary))
			.map((part) => part.text)
			.join(' … ')
	);

	function sourceWord(index: number): Selection {
		return { primary: index, linked: [index] };
	}

	function sameSelection(a: Selection | null, b: Selection) {
		return a?.primary === b.primary && a.linked.length === b.linked.length;
	}

	function toggle(selection: Selection) {
		pinned = sameSelection(pinned, selection) ? null : selection;
	}
	function interaction(selection: Selection) {
		return {
			onpointerenter: () => (hovered = selection),
			onpointerleave: () => (hovered = null),
			onfocus: () => (focused = selection),
			onblur: () => (focused = null),
			onclick: () => toggle(selection)
		};
	}
</script>

<div class="analysis-grid">
	<section class="analysis-main" aria-label="Sentence analysis">
		<div class="analysis-line">
			<h2 class="field-label">Systean</h2>
			<p class="token-line">
				{#each result.words as token, index (token.written.start)}
					{result.analysis.written.slice(
						result.words[index - 1]?.written.end ?? 0,
						token.written.start
					)}<button
						type="button"
						class={{ active: active.linked.includes(index) }}
						aria-pressed={pinned?.linked.includes(index) ?? false}
						aria-controls={inspectorId}
						{...interaction(sourceWord(index))}>{token.surface}</button
					>
				{/each}{result.analysis.written.slice(result.words.at(-1)?.written.end ?? 0)}
			</p>
			<p class="help">Hover, focus, or tap a word in either line.</p>
		</div>
		<div class="analysis-line">
			<h2 class="field-label">English</h2>
			<p class="english-line">
				{#each englishParts as piece (piece.start)}{piece.before}<button
						type="button"
						aria-pressed={sameSelection(pinned, piece.selection)}
						aria-controls={inspectorId}
						{...interaction(piece.selection)}
						>{#if piece.selection.linked.some((index) => active.linked.includes(index))}<mark
								>{piece.text}</mark
							>{:else}{piece.text}{/if}</button
					>{/each}{result.analysis.english.slice(englishParts.at(-1)?.end ?? 0)}
			</p>
		</div>
		<div class="analysis-line pronunciation-line">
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

	{#if word}
		<aside class="word-inspector" id={inspectorId} aria-label="Word inspector">
			<div class="word-heading">
				<div>
					<h2>{word.surface}</h2>
					{#if word.pronunciation}<p class="phonemes">/{word.pronunciation}/</p>{/if}
				</div>
				{#if word.root}
					<a class="subtle-link" href={'/dictionary?word=' + encodeURIComponent(word.root)}
						>Dictionary</a
					>
				{/if}
			</div>
			<div class="word-section" aria-live={focused !== null ? 'polite' : 'off'}>
				<h3 class="field-label">On its own</h3>
				<p>
					<strong>{word.gloss}</strong>{#if word.root && word.root !== word.surface.toLowerCase()}
						<span class="help">· Root {word.root}</span>{/if}
				</p>
				<p class="help">{word.definition}</p>
			</div>
			<div class="word-section">
				<h3 class="field-label">In this sentence</h3>
				<p>{context || 'Expressed by the sentence structure'}</p>
				<p class="help">{word.role}</p>
				{#if word.reference}
					{@const reference = word.reference}
					<a
						class="subtle-link"
						href={`#sentence-${reference.sentence}`}
						onclick={() => onReference(reference.sentence)}
					>
						Sentence {reference.sentence}{reference.mention === null
							? ''
							: ` · Name ${reference.mention} (${reference.name})`}
					</a>
				{/if}
			</div>
			{#if word.morphology.length}
				<div class="word-section">
					<h3 class="field-label">Morphology</h3>
					<p>
						{word.morphology.join(' + ')}
						<span class="help">· {word.morphology.length > 1 ? 'Name parts' : 'One part'}</span>
					</p>
					{#if word.syllables.length}
						<p class="help">
							Syllables {#each word.syllables as syllable, index (index)}{index
									? ' · '
									: ' '}{#if syllable.stressed}<strong>{syllable.spelling}</strong
									>{:else}{syllable.spelling}{/if}{/each}
						</p>
					{/if}
				</div>
			{/if}
			{#if word.letters.length}
				<div class="word-section">
					<h3 class="field-label">Letters and sounds</h3>
					<ul class="sound-list">
						{#each word.letters as letter, index (index)}
							<li aria-label={`${letter.symbol}, ${letter._type}, /${letter.pronunciation}/`}>
								<strong>{letter.symbol}</strong>
								<span class="phonemes">/{letter.pronunciation}/</span>
							</li>
						{/each}
					</ul>
				</div>
			{/if}
		</aside>
	{/if}
</div>
