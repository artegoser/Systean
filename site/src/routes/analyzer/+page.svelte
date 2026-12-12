<script lang="ts">
	import { onMount, tick } from 'svelte';
	import AnalysisError from '#lib/components/AnalysisError.svelte';
	import SentenceInspector from '#lib/components/SentenceInspector.svelte';
	import { InputError, loadEngine, type SysteanEngine } from '#lib/engine/index.js';
	import { linkedSentences, sampleSentences } from '#lib/examples.js';
	import type { EnglishStyle, Inspection, TextRange } from '#lib/types.js';

	type InputForm = 'written' | 'spoken';

	let engine = $state<SysteanEngine | null>(null);
	let source = $state(linkedSentences);
	let realization = $state<InputForm>('written');
	let englishStyle = $state<EnglishStyle>('exact');
	let analyzed = $state.raw<{ source: string; form: InputForm; sentences: Inspection[] } | null>(
		null
	);
	let failure = $state.raw<{ source: string; form: InputForm; error: InputError } | null>(null);
	let loadError = $state('');
	let selected = $state(0);
	let animateSentence = $state(false);
	let editor = $state<HTMLTextAreaElement>();
	let sentenceList = $state<HTMLOListElement>();
	let cursor: number | null = null;

	const sentences = $derived(analyzed?.sentences ?? []);
	const active = $derived(sentences[selected]);
	const current = $derived(analyzed?.source === source && analyzed?.form === realization);
	const error = $derived(
		failure?.source === source && failure.form === realization ? failure.error : null
	);

	onMount(async () => {
		const text = new URLSearchParams(location.search).get('text');
		if (text !== null) source = text;
		try {
			engine = await loadEngine();
		} catch (cause) {
			loadError = String(cause);
		}
	});

	$effect(() => {
		const loaded = engine;
		const input = source;
		const form = realization;
		const style = englishStyle;
		if (!loaded) return;
		if (!input.trim()) {
			analyzed = null;
			failure = null;
			return;
		}
		const timer = setTimeout(() => {
			try {
				const next = loaded.inspectText(input, form === 'spoken', style);
				const index =
					cursor === null ? Math.min(selected, next.length - 1) : sentenceAt(next, cursor);
				analyzed = { source: input, form, sentences: next };
				failure = null;
				void selectSentence(index);
			} catch (cause) {
				failure = {
					source: input,
					form,
					error: cause instanceof InputError ? cause : new InputError(String(cause))
				};
			}
		}, 110);
		return () => clearTimeout(timer);
	});

	function sentenceAt(choices: Inspection[], offset: number) {
		const index = choices.findIndex(
			(choice) => choice.source_range && offset < choice.source_range.end
		);
		return index === -1 ? choices.length - 1 : index;
	}

	function example(text: string) {
		source = text;
		realization = 'written';
		cursor = null;
		void selectSentence(0);
	}

	function readCaret(input: HTMLTextAreaElement) {
		if (document.activeElement !== input) return;
		cursor = input.selectionStart;
		if (current && sentences.length) void selectSentence(sentenceAt(sentences, cursor));
	}

	async function selectSentence(index: number, { focus = false, animate = false } = {}) {
		animateSentence = animate && index !== selected;
		selected = index;
		await tick();
		if (!sentenceList || index !== selected) return;
		const item = sentenceList.querySelector<HTMLButtonElement>(`[data-sentence="${index}"]`);
		if (!item) return;
		if (focus) item.focus({ preventScroll: true });
		const list = sentenceList.getBoundingClientRect();
		const bounds = item.getBoundingClientRect();
		sentenceList.scrollBy({
			left: Math.max(0, bounds.right - list.right) + Math.min(0, bounds.left - list.left),
			top: Math.max(0, bounds.bottom - list.bottom) + Math.min(0, bounds.top - list.top)
		});
	}

	function navigate(index: number, focus = false) {
		cursor = null;
		void selectSentence(index, { focus, animate: true });
	}

	function navigationKey(event: KeyboardEvent) {
		let next: number;
		switch (event.key) {
			case 'ArrowDown':
			case 'ArrowRight':
				next = Math.min(selected + 1, sentences.length - 1);
				break;
			case 'ArrowUp':
			case 'ArrowLeft':
				next = Math.max(0, selected - 1);
				break;
			case 'Home':
				next = 0;
				break;
			case 'End':
				next = sentences.length - 1;
				break;
			default:
				return;
		}
		event.preventDefault();
		navigate(next, true);
	}

	function selectInInput() {
		const range = active?.source_range;
		if (current && range) selectRange(range);
	}

	function selectRange(range: TextRange) {
		if (!editor) return;
		editor.focus();
		editor.setSelectionRange(range.start, range.end);
	}
</script>

<svelte:head><title>Text analyzer · Systean</title></svelte:head>

<header class="workbench-heading">
	<h1>Text analyzer</h1>
</header>

<section class="editor workbench-editor" aria-label="Text input">
	<div class="editor-head">
		<label for="sentence">Systean text</label>
		<label class="select-label" for="realization">
			<span>Input form</span>
			<select id="realization" bind:value={realization} onchange={() => (cursor = null)}>
				<option value="written">Written</option>
				<option value="spoken">Phonemes</option>
			</select>
		</label>
	</div>
	<textarea
		id="sentence"
		rows="3"
		bind:this={editor}
		bind:value={source}
		oninput={(event) => (cursor = event.currentTarget.selectionStart)}
		onselect={(event) => readCaret(event.currentTarget)}
		onclick={(event) => readCaret(event.currentTarget)}
		onkeyup={(event) => {
			if (event.key.startsWith('Arrow') || event.key === 'Home' || event.key === 'End')
				readCaret(event.currentTarget);
		}}
		placeholder={realization === 'spoken' ? 'Separate sentences with du' : 'Enter Systean text'}
		spellcheck="false"
		autocapitalize="off"
		aria-invalid={error ? 'true' : undefined}
		aria-describedby={error ? 'analysis-error-title analysis-error' : undefined}></textarea>
	{#if error}
		<AnalysisError {error} {source} spoken={realization === 'spoken'} onLocate={selectRange} />
	{/if}
	<div class="sample-list" aria-label="Examples">
		{#each sampleSentences as sample (sample.label)}
			<button class="chip" type="button" onclick={() => example(sample.source)}>
				{sample.label}
			</button>
		{/each}
		{#if realization === 'spoken'}<p class="help">Separate spoken sentences with du.</p>{/if}
	</div>
</section>

{#if loadError}
	<div class="feedback error" role="status">{loadError}</div>
{:else if !engine}
	<p class="feedback help" role="status">Loading the Systean engine…</p>
{/if}

{#if active && source.trim() && !error}
	<section class={['workbench-results', { multi: sentences.length > 1 }]} aria-label="Analysis">
		{#if sentences.length > 1}
			<nav class="sentence-navigator" aria-label="Sentences">
				<h2>Sentences</h2>
				<ol class="sentence-list" bind:this={sentenceList}>
					{#each sentences as result, index (index)}
						<li>
							<button
								type="button"
								id={`sentence-${index + 1}`}
								data-sentence={index}
								aria-current={index === selected ? 'true' : undefined}
								aria-controls="selected-analysis"
								tabindex={index === selected ? 0 : -1}
								onclick={() => navigate(index)}
								onkeydown={navigationKey}
							>
								<span>{result.analysis.written}</span>
								<span class="help">{result.analysis.english}</span>
							</button>
						</li>
					{/each}
				</ol>
			</nav>
		{/if}

		<div
			class={['workbench-detail', { 'animate-sentence': animateSentence }]}
			id="selected-analysis"
		>
			<div class="analysis-toolbar">
				<div class="sentence-controls">
					{#if sentences.length > 1}
						<button
							class="chip"
							type="button"
							disabled={selected === 0}
							onclick={() => navigate(selected - 1)}
						>
							Previous
						</button>
						<button
							class="chip"
							type="button"
							disabled={selected === sentences.length - 1}
							onclick={() => navigate(selected + 1)}
						>
							Next
						</button>
					{/if}
				</div>
				<button
					class="chip"
					type="button"
					disabled={!current || !active.source_range}
					onclick={selectInInput}
				>
					Select in input
				</button>
			</div>
			{#key `${selected}:${active.analysis.written}`}
				<SentenceInspector
					result={active}
					{sentences}
					sentenceIndex={selected}
					bind:englishStyle
					onReference={(sentence) => navigate(sentence, true)}
				/>
			{/key}
		</div>
	</section>
{/if}
