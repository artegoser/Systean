<script lang="ts">
	import { onMount } from 'svelte';
	import { loadEngine } from '$lib/engine';
	import { analyzerLink, quotedMessage } from '$lib/examples';

	const introduction =
		'Systean is a constructed language designed to be unambiguous at every level.';
	let english = $state('');

	onMount(async () => {
		try {
			const engine = await loadEngine();
			english = engine.analyze(quotedMessage).english;
		} catch {
			// The example remains available to open in the Workbench.
		}
	});
</script>

<svelte:head>
	<title>About · Systean</title>
	<meta name="description" content={introduction} />
</svelte:head>

<section class="about" aria-labelledby="about-title">
	<div class="about-intro">
		<div class="about-title">
			<img src="/systean-logo.png" alt="" width="56" height="56" />
			<h1 id="about-title">Systean</h1>
		</div>
		<p>
			{introduction} Letters have fixed sounds, and words have defined meanings. The grammar determines
			how words fit together, what an operator applies to, and what each reference points to.
		</p>
		<a class="primary" href="/learn">Start learning</a>
	</div>
	<figure class="about-example">
		<blockquote>{quotedMessage}</blockquote>
		<figcaption>
			{#if english}<p>{english}</p>{/if}
			<a class="subtle-link" href={analyzerLink(quotedMessage)}>Inspect this sentence</a>
		</figcaption>
	</figure>
</section>
