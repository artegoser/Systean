<script lang="ts">
	import { onMount } from 'svelte';
	import Letter from '#lib/components/Letter.svelte';
	import { loadEngine, type SysteanEngine } from '#lib/engine/index.js';
	import type { Alphabet } from '#lib/types.js';

	let engine = $state<SysteanEngine | null>(null);
	let alphabet = $state<Alphabet | null>(null);
	let input = $state('Systean');
	const reading = $derived.by(() => {
		if (!engine || !input.trim()) return null;
		try {
			return { pronunciation: engine.pronounce(input) };
		} catch (cause) {
			return { error: String(cause) };
		}
	});
	let loadingError = $state('');

	onMount(async () => {
		try {
			engine = await loadEngine();
			alphabet = engine.alphabet();
		} catch (cause) {
			loadingError = String(cause);
		}
	});
</script>

<svelte:head><title>Alphabet · Systean</title></svelte:head>

<div class="alphabet-page">
	<div class="page-heading">
		<h1>Systean alphabet</h1>
		<p>Each letter always has the same sound.</p>
	</div>
	<div class="alphabet-input">
		<label for="spelling" class="sr-only">Systean spelling</label>
		<input id="spelling" type="text" bind:value={input} placeholder="Enter a word" />
		{#if loadingError || reading?.error}
			<p class="feedback error" role="alert">{loadingError || reading?.error}</p>
		{:else if reading?.pronunciation}
			<p class="phonemes" aria-live="polite">/{reading.pronunciation}/</p>
		{:else if !engine}
			<p class="help" role="status">Loading the Systean engine…</p>
		{/if}
	</div>
	{#if alphabet}
		<div class="alphabet-grid" aria-label="Systean letters">
			{#each alphabet.letters as letter (letter.symbol)}<Letter {letter} />{/each}
		</div>
	{/if}
</div>
