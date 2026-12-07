<script lang="ts">
	import { onMount } from 'svelte';
	import SentenceInspector from '$lib/components/SentenceInspector.svelte';
	import { InputError, loadEngine, type SysteanEngine } from '$lib/engine';
	import { sampleSentences } from '$lib/examples';
	import type { Inspection } from '$lib/types';

	let engine = $state<SysteanEngine | null>(null);
	let source = $state(sampleSentences[0].source);
	let realization = $state<'written' | 'spoken'>('written');
	let results = $state.raw<Inspection[]>([]);
	let error = $state<InputError | null>(null);
	let selectedSentence = $state(1);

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
			results = [];
			error = null;
			return;
		}
		const timer = setTimeout(() => {
			try {
				results = current.inspectText(input, spoken);
				error = null;
			} catch (cause) {
				results = [];
				error = cause instanceof InputError ? cause : new InputError(String(cause));
			}
		}, 110);
		return () => clearTimeout(timer);
	});

	function example(text: string) {
		source = text;
		realization = 'written';
		error = null;
		selectedSentence = 1;
	}

	function selectSentence(sentence: number) {
		selectedSentence = sentence;
	}
</script>

<svelte:head><title>Text analyzer · Systean</title></svelte:head>

<div class="page-heading">
	<h1>Text analyzer</h1>
	<p>Inspect the meaning, pronunciation, and grammar of one or more sentences.</p>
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
		rows="4"
		bind:value={source}
		oninput={() => (error = null)}
		placeholder="Enter Systean text"
		aria-invalid={error ? 'true' : undefined}
	></textarea>
	<div class="sample-list" aria-label="Example sentences">
		{#each sampleSentences as sample (sample.label)}
			<button class="chip" type="button" onclick={() => example(sample.source)}
				>{sample.label}</button
			>
		{/each}
	</div>
	{#if realization === 'spoken'}<p class="help">Use du between spoken sentences.</p>{/if}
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
{:else if source.trim() && results.length}
	{#each results as result, index (result)}
		{@const sentence = index + 1}
		{@const expanded =
			results.length === 1 || sentence === Math.min(selectedSentence, results.length)}
		<article id={`sentence-${sentence}`} class="analysis-sentence">
			{#if results.length > 1}
				<button
					class="sentence-preview"
					aria-expanded={expanded}
					aria-controls={`analysis-${sentence}`}
					onclick={() => selectSentence(expanded ? 0 : sentence)}
				>
					{#if expanded}
						<span class="field-label">Collapse analysis</span>
					{:else}
						<span>{result.analysis.written}</span>
						<span class="help">{result.analysis.english}</span>
					{/if}
				</button>
			{/if}
			<div id={`analysis-${sentence}`} hidden={!expanded}>
				{#if expanded}
					<SentenceInspector
						{result}
						inspectorId={index === 0 ? 'word-inspector' : `word-inspector-${sentence}`}
						previousSentence={index}
						onReference={selectSentence}
					/>
				{/if}
			</div>
		</article>
	{/each}
{:else if !engine}
	<p class="feedback help" role="status">Loading the Systean engine…</p>
{/if}
