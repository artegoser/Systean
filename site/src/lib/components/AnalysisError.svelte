<script lang="ts">
	import type { InputError } from '$lib/engine';
	import type { TextRange } from '$lib/types';

	let {
		error,
		source,
		spoken,
		onLocate
	}: { error: InputError; source: string; spoken: boolean; onLocate: (range: TextRange) => void } =
		$props();

	const excerpt = $derived.by(() => {
		if (!error.range) return null;
		const { start, end } = error.range;
		const prefix = Array.from(source.slice(0, start).split('\n').at(-1) ?? '');
		const match = Array.from(source.slice(start, end));
		const suffix = Array.from(source.slice(end).split('\n')[0]);
		return {
			before: (prefix.length > 48 ? '…' : '') + prefix.slice(-48).join(''),
			match: match.slice(0, 112).join('') + (match.length > 112 ? '…' : ''),
			after: suffix.slice(0, 48).join('') + (suffix.length > 48 ? '…' : '')
		};
	});
</script>

<section class="analysis-diagnostic" aria-labelledby="analysis-error-title">
	<div class="diagnostic-header">
		<h2 id="analysis-error-title">{error.guidance?.title ?? 'Check this expression'}</h2>
		{#if error.range}
			{@const range = error.range}
			<button class="chip" type="button" onclick={() => onLocate(range)}>Go to error</button>
		{/if}
	</div>
	<p id="analysis-error" role="status">{error.guidance?.help ?? error.detail}</p>
	{#if excerpt}
		<code class="diagnostic-excerpt"
			>{excerpt.before}<mark class:insertion={!excerpt.match}>{excerpt.match}</mark
			>{excerpt.after}</code
		>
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
