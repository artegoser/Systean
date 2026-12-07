<script lang="ts">
	import { onMount } from 'svelte';
	import SentenceInspector from '$lib/components/SentenceInspector.svelte';
	import { InputError, loadEngine, type SysteanEngine } from '$lib/engine';
	import { sampleSentences } from '$lib/examples';
	import type { Inspection } from '$lib/types';

	let engine = $state<SysteanEngine | null>(null);
	let source = $state(sampleSentences[0].source);
	let realization = $state<'written' | 'spoken'>('written');
	let result = $state.raw<Inspection | null>(null);
	let error = $state<InputError | null>(null);

	onMount(async () => {
		const text = new URLSearchParams(location.search).get('text');
		if (text) source = text;
		try {
			engine = await loadEngine();
		} catch (cause) {
			error = new InputError(String(cause));
		}
	});

	$effect(() => {
		const current = engine;
		const input = source;
		const spoken = realization === 'spoken';
		if (!current) return;
		if (!input.trim()) {
			result = null;
			error = null;
			return;
		}
		const timer = setTimeout(() => {
			try {
				result = current.inspect(input, spoken);
				error = null;
			} catch (cause) {
				result = null;
				error = cause instanceof InputError ? cause : new InputError(String(cause));
			}
		}, 110);
		return () => clearTimeout(timer);
	});

	function example(text: string) {
		source = text;
		realization = 'written';
		error = null;
	}
</script>

<svelte:head><title>Sentence analyzer · Systean</title></svelte:head>

<div class="page-heading">
	<h1>Sentence analyzer</h1>
	<p>See what each word means and how the sentence fits together.</p>
</div>

<section class="editor" aria-label="Sentence input">
	<div class="editor-head">
		<label for="sentence">Systean input</label>
		<label class="select-label" for="realization"
			><span>Input form</span>
			<select id="realization" bind:value={realization} onchange={() => (error = null)}>
				<option value="written">Written</option>
				<option value="spoken">Phonemes</option>
			</select>
		</label>
	</div>
	<textarea
		id="sentence"
		rows="2"
		bind:value={source}
		oninput={() => (error = null)}
		placeholder="Enter a Systean sentence"
		aria-invalid={error ? 'true' : undefined}
	></textarea>
	<div class="sample-list" aria-label="Example sentences">
		{#each sampleSentences as sample (sample.label)}
			<button class="chip" type="button" onclick={() => example(sample.source)}
				>{sample.label}</button
			>
		{/each}
	</div>
</section>

{#if error}
	<div class="feedback error" role="status">
		<p>{error.message}</p>
		{#if error.range}
			<code
				>{source.slice(0, error.range.start)}<mark
					>{source.slice(error.range.start, error.range.end) || ' '}</mark
				>{source.slice(error.range.end)}</code
			>
		{/if}
	</div>
{:else if result && source.trim()}
	{#key result}<SentenceInspector {result} />{/key}
{:else if !engine}
	<p class="feedback help" role="status">Loading the Systean engine…</p>
{/if}
