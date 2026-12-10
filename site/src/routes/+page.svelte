<script lang="ts">
	import { asset, resolve } from '$app/paths';
	import { analyzerLink } from '#lib/examples.js';

	const question = 'Kes tu vedi mi?';
</script>

<svelte:head>
	<title>Systean · A constructed language</title>
	<meta
		name="description"
		content="Systean is a constructed language for writing and speaking with precise meaning."
	/>
</svelte:head>

<section class="about" aria-labelledby="about-title">
	<div class="about-intro">
		<div class="about-title">
			<img src={asset('systean-logo.png')} alt="" width="56" height="56" />
			<h1 id="about-title">Systean</h1>
		</div>
		<p class="about-lead">A constructed language for writing and speaking with precise meaning.</p>
		<p>
			It gives each letter a fixed sound and each word a defined sense. The same grammar shows who
			does what in writing and speech.
		</p>
		<a class="primary" href={resolve('/learn')}>Start learning</a>
	</div>

	<figure class="about-example">
		<figcaption>Your first sentences</figcaption>
		<dl>
			<div>
				<dt><code>Mi vedi tu.</code></dt>
				<dd>I see you.</dd>
			</div>
			<div>
				<dt><code>Mi <strong>ne</strong> vedi tu.</code></dt>
				<dd>I do not see you.</dd>
			</div>
			<div>
				<dt><code><strong>Kes</strong> tu vedi mi?</code></dt>
				<dd>Do you see me?</dd>
			</div>
		</dl>
		<a class="subtle-link" href={resolve(analyzerLink(question))}>
			Inspect the question in the Workbench
		</a>
	</figure>
</section>

<section class="about-grammar" aria-labelledby="about-grammar-title">
	<h2 id="about-grammar-title">How the grammar works</h2>
	<dl>
		<div>
			<dt>Who does what</dt>
			<dd>With <code>vedi</code>, the person who sees comes first, then what they see.</dd>
		</div>
		<div>
			<dt>What negation applies to</dt>
			<dd>
				<code>ne</code> negates the predicate. Use <code>ne ki … ku</code> to negate a whole clause.
			</dd>
		</div>
		<div>
			<dt>How to refer back</dt>
			<dd>
				<code>na</code> introduces a name. You can label a person or thing and refer to it in a later
				sentence.
			</dd>
		</div>
	</dl>
	<p>Systean is in active development.</p>
</section>
