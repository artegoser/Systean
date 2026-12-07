<script lang="ts">
	import { onMount } from 'svelte';
	import { loadEngine, type SysteanEngine } from '$lib/engine';
	import { lessons } from '$lib/lessons';

	let engine = $state<SysteanEngine | null>(null);
	let current = $state(0);
	let completed = $state<string[]>([]);
	let answer = $state('');
	let feedback = $state<{ text: string; correct: boolean } | null>(null);
	let loadingError = $state('');
	const lesson = $derived(lessons[current]);

	onMount(async () => {
		try {
			const progress: unknown = JSON.parse(localStorage.getItem('systean-lessons') ?? '[]');
			if (Array.isArray(progress))
				completed = lessons.map(({ id }) => id).filter((id) => progress.includes(id));
		} catch {
			// The lessons still work when browser storage is disabled.
		}
		try {
			engine = await loadEngine();
		} catch (cause) {
			loadingError = String(cause);
		}
	});

	function choose(index: number) {
		current = index;
		answer = '';
		feedback = null;
	}

	function checkAnswer() {
		if (!engine || !answer.trim()) return;
		try {
			const actual = engine.analyze(answer);
			const expected = engine.analyze(lesson.answer);
			const correct = JSON.stringify(actual.meaning) === JSON.stringify(expected.meaning);
			feedback = {
				correct,
				text: correct
					? `Correct. ${expected.english}`
					: `Your sentence means “${actual.english}” ${lesson.hint}`
			};
			if (correct && !completed.includes(lesson.id)) {
				completed = [...completed, lesson.id];
				try {
					localStorage.setItem('systean-lessons', JSON.stringify(completed));
				} catch {
					/* Optional progress storage. */
				}
			}
		} catch (cause) {
			feedback = { text: `${String(cause)} ${lesson.hint}`, correct: false };
		}
	}

	function analyzerLink(source: string) {
		return `/analyzer?text=${encodeURIComponent(source)}`;
	}
</script>

<svelte:head><title>Learn Systean</title></svelte:head>

<section class="learn-intro" aria-labelledby="learn-title">
	<img src="/systean-logo.png" alt="" width="128" height="128" />
	<h1 id="learn-title">Systean</h1>
	<p>Unambiguity in every aspect</p>
	<a class="primary" href="#lessons">Start learning</a>
</section>

<div class="lesson-grid" id="lessons">
	<nav class="lesson-nav" aria-label="Lessons">
		<h2>Lessons · {completed.length} of {lessons.length} complete</h2>
		<ol>
			{#each lessons as item, index (item.id)}
				<li>
					<button
						type="button"
						aria-current={index === current ? 'step' : undefined}
						onclick={() => choose(index)}
					>
						<span class="lesson-number">{index + 1}</span>
						{item.title}{#if completed.includes(item.id)}<span class="sr-only">
								(completed)</span
							>{/if}
					</button>
				</li>
			{/each}
		</ol>
	</nav>

	{#key lesson.id}
		<section class="lesson-panel" aria-labelledby="lesson-title">
			<h2 id="lesson-title">{lesson.title}</h2>
			<p>{lesson.summary}</p>
			<dl class="lesson-examples">
				{#each lesson.examples as example (example.source)}
					<div class="lesson-example">
						<div>
							<dt>{example.source}</dt>
							<dd>{example.english}</dd>
						</div>
						<a
							class="subtle-link"
							href={analyzerLink(example.source)}
							aria-label={'Inspect ' + example.source}>Inspect</a
						>
					</div>
				{/each}
			</dl>
			<form
				class="practice"
				onsubmit={(event) => {
					event.preventDefault();
					checkAnswer();
				}}
			>
				<h3>Practice</h3>
				<label for="answer">{lesson.prompt}</label>
				<div class="practice-action">
					<input
						id="answer"
						type="text"
						placeholder="Your Systean sentence"
						bind:value={answer}
						oninput={() => (feedback = null)}
					/>
					<button class="primary" type="submit" disabled={!engine || !answer.trim()}
						>Check answer</button
					>
				</div>
				{#if feedback}<p
						class={feedback.correct ? 'feedback success' : 'feedback error'}
						role="status"
					>
						{feedback.text}
					</p>{/if}
				{#if loadingError}<p class="feedback error" role="alert">{loadingError}</p>{/if}
				<details>
					<summary>Show answer</summary>
					<p><a class="subtle-link" href={analyzerLink(lesson.answer)}>{lesson.answer}</a></p>
				</details>
			</form>
			{#if feedback?.correct && current + 1 < lessons.length}
				<button class="chip lesson-next" type="button" onclick={() => choose(current + 1)}
					>Next lesson</button
				>
			{/if}
		</section>
	{/key}
</div>
