<script lang="ts">
	import type { InputError } from '#lib/engine/index.js';
	import type { TextRange } from '#lib/types.js';

	let {
		error,
		source,
		spoken,
		onLocate
	}: { error: InputError; source: string; spoken: boolean; onLocate: (range: TextRange) => void } =
		$props();

	function shorten(text: string, head: number, tail: number) {
		const characters = Array.from(text);
		if (characters.length <= head + tail) return text;
		return (
			characters.slice(0, head).join('') + '…' + characters.slice(characters.length - tail).join('')
		);
	}

	const excerpt = $derived.by(() => {
		const ranges = error.related.length
			? [...error.related].sort((a, b) => a.start - b.start)
			: error.range
				? [error.range]
				: [];
		if (!ranges.length) return null;

		const prefix = source.slice(0, ranges[0].start).split('\n').at(-1) ?? '';
		return {
			before: shorten(prefix, 0, 48),
			parts: ranges.map((range, index) => {
				const next = ranges[index + 1];
				const after = next
					? source.slice(range.end, next.start)
					: source.slice(range.end).split('\n')[0];
				return {
					range,
					text: shorten(source.slice(range.start, range.end), 92, 20),
					after: shorten(after, 48, next ? 32 : 0)
				};
			})
		};
	});
</script>

<section class="analysis-diagnostic" aria-labelledby="analysis-error-title">
	<div role="status">
		<h2 id="analysis-error-title">{error.guidance?.title ?? 'Check this expression'}</h2>
		<p id="analysis-error">{error.guidance?.help ?? error.detail}</p>
	</div>
	{#if excerpt}
		<code class="diagnostic-excerpt">
			{excerpt.before}{#each excerpt.parts as part (part.range.start)}<button
					type="button"
					class="diagnostic-location"
					class:insertion={!part.text}
					aria-label={part.text ? `Select “${part.text}” in the input` : 'Go to the missing text'}
					onclick={() => onLocate(part.range)}
				>
					{part.text}
				</button>{part.after}{/each}
		</code>
	{/if}
	{#if error.guidance?.examples.length}
		<div class="diagnostic-examples">
			{#if error.guidance.examples.length === 1}
				<span>{spoken ? 'Written example' : 'Example'}</span>
			{/if}
			{#each error.guidance.examples as example (example)}
				<code>{example}</code>
			{/each}
		</div>
	{/if}
</section>
