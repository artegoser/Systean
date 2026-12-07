<script lang="ts">
	import { onMount } from 'svelte';
	import { loadEngine } from '$lib/engine';
	import type { DictionaryEntry } from '$lib/types';

	let entries = $state.raw<DictionaryEntry[]>([]);
	let query = $state('');
	let error = $state('');
	let loading = $state(true);
	const filtered = $derived.by(() => {
		const needle = query.trim().toLowerCase();
		return needle
			? entries.filter((entry) =>
					[entry.root, entry.pronounced_as, entry.gloss, entry.definition].some((value) =>
						value?.toLowerCase().includes(needle)
					)
				)
			: entries;
	});

	onMount(async () => {
		query = new URLSearchParams(location.search).get('word') ?? '';
		try {
			entries = (await loadEngine()).dictionary();
		} catch (cause) {
			error = String(cause);
		} finally {
			loading = false;
		}
	});
</script>

<svelte:head><title>Dictionary · Systean</title></svelte:head>

<div class="page-heading">
	<h1>Dictionary</h1>
	<p>Look up a Systean root, a spoken form, or an English meaning.</p>
</div>
<div class="reference-panel">
	<label for="lookup">Find a word</label>
	<input id="lookup" type="search" bind:value={query} placeholder="Try aud or hear" />
	{#if loading}<p class="help" role="status">Loading the Systean engine…</p>
	{:else if error}<p class="feedback error" role="alert">{error}</p>
	{:else}<p class="help" role="status">
			{filtered.length === 0
				? 'No matching words.'
				: `${filtered.length} of ${entries.length} words`}
		</p>{/if}
</div>
{#if filtered.length}
	<div class="dictionary-results">
		{#each filtered as entry (entry.root)}
			<article class="dictionary-entry">
				<h2>
					{entry.root}{#if entry.pronounced_as}
						<span class="help">· {entry.pronounced_as}</span>{/if}
				</h2>
				<p><strong>{entry.gloss}</strong></p>
				<p class="help">{entry.definition}</p>
				{#if entry.takes.length}<p class="help">{entry.takes.join(' · ')} → {entry.result}</p>{/if}
			</article>
		{/each}
	</div>
{/if}
