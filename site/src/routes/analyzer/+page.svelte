<script lang="ts">
	import { onMount } from 'svelte';
	import { loadEngine, type SysteanEngine } from '$lib/engine';
	import { app_state } from '$lib/state.svelte';
	import type { Analysis } from '$lib/types';

	let engine = $state<SysteanEngine | null>(null);
	let source = $state('Ke tu audi mi?');
	let realization = $state<'written' | 'spoken'>('written');
	let result = $state<Analysis | null>(null);
	let error = $state('');

	app_state.current_tab = 3;

	onMount(async () => {
		try {
			engine = await loadEngine();
			analyze();
		} catch (cause) {
			error = String(cause);
		}
	});

	function analyze() {
		if (!engine) return;
		try {
			result = realization === 'written' ? engine.analyze(source) : engine.hear(source);
			error = '';
		} catch (cause) {
			result = null;
			error = String(cause);
		}
	}
</script>

<svelte:head>
	<title>Systean analyzer</title>
</svelte:head>

<div class="w-full max-w-220 space-y-4 my-6">
	<h1 class="big-text">Systean analyzer</h1>
	<form
		class="space-y-3"
		onsubmit={(event) => {
			event.preventDefault();
			analyze();
		}}
	>
		<label class="block" for="realization">Input form</label>
		<select id="realization" class="input m-0" bind:value={realization}>
			<option value="written">Written Systean</option>
			<option value="spoken">Systean phonemes</option>
		</select>
		<label class="block" for="sentence">Sentence</label>
		<textarea id="sentence" class="input m-0 w-full" rows="3" bind:value={source}></textarea>
		<button class="input m-0" type="submit" disabled={!engine || !source.trim()}> Analyze </button>
	</form>
	{#if error}
		<p class="text-red-400" role="alert">{error}</p>
	{:else if result}
		<dl class="space-y-3" aria-live="polite">
			<div>
				<dt class="small-text">English</dt>
				<dd class="text-2xl font-bold">{result.english}</dd>
			</div>
			<div>
				<dt class="small-text">Systean</dt>
				<dd>{result.written}</dd>
			</div>
			<div>
				<dt class="small-text">Pronunciation</dt>
				<dd class="font-mono">/{result.pronunciation}/</dd>
			</div>
		</dl>
		<details>
			<summary>Formal meaning</summary>
			<pre class="overflow-auto">{JSON.stringify(result.meaning, null, 2)}</pre>
		</details>
	{/if}
</div>
