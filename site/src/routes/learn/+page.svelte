<script lang="ts">
	import { resolve } from '$app/paths';
	import { onMount, tick } from 'svelte';
	import { loadEngine, type SysteanEngine } from '#lib/engine/index.js';
	import { analyzerLink } from '#lib/examples.js';
	import { exerciseAt, exercisesPerLesson, lessons, practiceAnalysis } from '#lib/lessons.js';

	interface Progress {
		cursor: number;
		correct: number;
	}
	interface SavedCourse {
		lesson: string;
		progress: Record<string, Progress>;
	}

	const storageKey = 'systean-course-v1';
	let engine = $state<SysteanEngine | null>(null);
	let loadingError = $state('');
	let current = $state(0);
	let cursor = $state(0);
	let progress = $state<Record<string, Progress>>({});
	let answer = $state('');
	let result = $state<{ status: 'correct' | 'retry' | 'revealed'; message: string } | null>(null);
	let promptElement = $state<HTMLElement>();
	let writingInput = $state<HTMLInputElement>();

	const lesson = $derived(lessons[current]);
	const analyze = $derived.by(() => {
		const currentEngine = engine;
		return currentEngine && ((text: string) => practiceAnalysis(currentEngine.inspectText(text)));
	});
	const exercise = $derived(analyze && exerciseAt(lesson, cursor, analyze));
	const examples = $derived(analyze ? lesson.examples.map(analyze) : []);
	const dictionary = $derived(new Map(engine?.dictionary().map((entry) => [entry.root, entry])));
	const completed = $derived(
		lessons.filter((item) => progress[item.id]?.correct >= exercisesPerLesson).length
	);
	const solved = $derived(progress[lesson.id]?.correct ?? 0);
	const answered = $derived(result?.status === 'correct' || result?.status === 'revealed');

	onMount(async () => {
		try {
			const stored = JSON.parse(localStorage.getItem(storageKey) ?? 'null') as SavedCourse | null;
			for (const { id } of lessons) {
				const entry = stored?.progress?.[id];
				if (
					entry &&
					Number.isSafeInteger(entry.cursor) &&
					Number.isSafeInteger(entry.correct) &&
					entry.cursor >= entry.correct &&
					entry.correct >= 0 &&
					entry.correct <= exercisesPerLesson
				) {
					progress[id] = entry;
				}
			}
			const previous = lessons.findIndex(({ id }) => id === stored?.lesson);
			if (previous >= 0) selectLesson(previous);
		} catch {
			// Browser storage is optional.
		}
		try {
			engine = await loadEngine();
		} catch (cause) {
			loadingError = String(cause);
		}
	});

	function record(correct: boolean) {
		progress[lesson.id] = {
			cursor: cursor + 1,
			correct: Math.min(solved + Number(correct), exercisesPerLesson)
		};
		saveProgress();
	}

	function saveProgress() {
		const course: SavedCourse = { lesson: lessons[current].id, progress };
		try {
			localStorage.setItem(storageKey, JSON.stringify(course));
		} catch {
			// Keep progress in memory if browser storage is unavailable.
		}
	}

	function clearAnswer() {
		answer = '';
		result = null;
	}

	function selectLesson(index: number) {
		current = index;
		cursor = progress[lessons[index].id]?.cursor ?? 0;
		clearAnswer();
		saveProgress();
	}

	async function moveToExercise() {
		await tick();
		if (exercise?.mode === 'write') writingInput?.focus();
		else promptElement?.focus();
	}

	async function nextExercise() {
		cursor = progress[lesson.id].cursor;
		clearAnswer();
		await moveToExercise();
	}

	async function nextLesson() {
		selectLesson(current + 1);
		await moveToExercise();
	}

	function checkAnswer(event: SubmitEvent) {
		event.preventDefault();
		if (!analyze || !exercise || !answer.trim() || answered) return;
		try {
			if (exercise.mode === 'write') {
				const actual = analyze(answer);
				if (JSON.stringify(actual.meaning) !== JSON.stringify(exercise.expected.meaning)) {
					result = {
						status: 'retry',
						message: `Your answer means “${actual.english}” ${lesson.hint}`
					};
					return;
				}
			} else if (answer !== exercise.expected.english) {
				result = { status: 'retry', message: lesson.hint };
				return;
			}
			result = { status: 'correct', message: 'Correct.' };
			record(true);
		} catch (cause) {
			result = { status: 'retry', message: `${String(cause)} ${lesson.hint}` };
		}
	}

	function revealAnswer() {
		result = { status: 'revealed', message: 'Example answer' };
		record(false);
	}
</script>

<svelte:head><title>Learn · Systean</title></svelte:head>

<section aria-labelledby="course-title">
	<div class="course-heading">
		<h1 id="course-title">Learn Systean</h1>
		<p>{completed} of {lessons.length} lessons complete</p>
	</div>
	<div class="lesson-grid">
		<nav class="lesson-nav" aria-label="Lessons">
			<ol>
				{#each lessons as item, index (item.id)}
					<li>
						<button
							type="button"
							aria-current={index === current ? 'step' : undefined}
							onclick={() => selectLesson(index)}
						>
							<span>{item.title}</span>
							{#if progress[item.id]?.correct >= exercisesPerLesson}
								<span class="lesson-done">Done</span>
							{/if}
						</button>
					</li>
				{/each}
			</ol>
			<div class="lesson-picker">
				<label for="course-lesson">Lesson</label>
				<select
					id="course-lesson"
					value={current}
					onchange={(event) => selectLesson(Number(event.currentTarget.value))}
				>
					{#each lessons as item, index (item.id)}
						<option value={index}>{item.title}</option>
					{/each}
				</select>
			</div>
		</nav>

		<section class="lesson-panel" aria-labelledby="lesson-title">
			<header class="lesson-heading">
				<h2 id="lesson-title">{lesson.title}</h2>
				<p>{solved} / {exercisesPerLesson} correct</p>
			</header>
			<p class="lesson-rule">{lesson.rule}</p>
			{#if engine}
				<dl class="lesson-examples">
					{#each examples as example (example.written)}
						<div class="lesson-example">
							<div>
								<dt>{example.written}</dt>
								<dd>{example.english}</dd>
							</div>
							<a
								class="subtle-link"
								href={resolve(analyzerLink(example.written))}
								aria-label={'Inspect ' + example.written}
							>
								Inspect
							</a>
						</div>
					{/each}
				</dl>
				<details class="vocabulary">
					<summary>Vocabulary for this lesson</summary>
					<dl>
						{#each lesson.vocabulary as root (root)}
							{@const word = dictionary.get(root)}
							{#if word}
								<div>
									<dt>{word.root}</dt>
									<dd>{word.gloss}</dd>
								</div>
							{/if}
						{/each}
					</dl>
				</details>
			{/if}

			{#if exercise}
				<form class="practice" onsubmit={checkAnswer}>
					<h3>
						{exercise.mode === 'write'
							? 'Write in Systean'
							: exercise.mode === 'read'
								? 'Read the sentence'
								: 'Read the pronunciation'}
					</h3>
					<p
						id="exercise-prompt"
						class={exercise.mode === 'phonemes' ? 'phonemes' : undefined}
						tabindex="-1"
						bind:this={promptElement}
					>
						{exercise.prompt}
					</p>
					{#if exercise.mode === 'write'}
						<label class="sr-only" for="answer">Your Systean sentence</label>
						<input
							id="answer"
							type="text"
							placeholder="Your Systean sentence"
							bind:this={writingInput}
							bind:value={answer}
							aria-describedby="exercise-prompt"
							autocomplete="off"
							spellcheck="false"
							readonly={answered}
							oninput={() => (result = null)}
						/>
					{:else}
						<fieldset disabled={answered}>
							<legend class="sr-only">Choose the English meaning</legend>
							{#each exercise.choices as choice (choice)}
								<label class="answer-choice">
									<input
										type="radio"
										name="choice"
										value={choice}
										bind:group={answer}
										onchange={() => (result = null)}
									/>
									{choice}
								</label>
							{/each}
						</fieldset>
					{/if}

					<div aria-live="polite">
						{#if result}
							<div
								class={[
									'feedback',
									{ error: result.status === 'retry', success: result.status === 'correct' }
								]}
							>
								<p>{result.message}</p>
								{#if answered}
									<p class="practice-solution">
										<a class="subtle-link" href={resolve(analyzerLink(exercise.expected.written))}>
											{exercise.expected.written}
										</a>
										<span>{exercise.expected.english}</span>
									</p>
								{/if}
							</div>
						{/if}
					</div>

					<div class="practice-action">
						{#if answered}
							<button class="primary" type="button" onclick={nextExercise}>Next exercise</button>
							{#if solved >= exercisesPerLesson && current + 1 < lessons.length}
								<button class="chip" type="button" onclick={nextLesson}>Next lesson</button>
							{/if}
						{:else}
							<button class="primary" type="submit" disabled={!answer.trim()}>Check answer</button>
							<button class="chip" type="button" onclick={revealAnswer}>Show answer</button>
						{/if}
					</div>
				</form>
			{:else if loadingError}
				<p class="feedback error" role="alert">{loadingError}</p>
			{:else}
				<p class="help" role="status">Loading exercises…</p>
			{/if}
		</section>
	</div>
</section>
