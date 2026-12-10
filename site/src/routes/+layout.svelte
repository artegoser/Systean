<script lang="ts">
	import type { Snippet } from 'svelte';
	import Header from '#lib/components/Header.svelte';
	import '../app.css';

	let { children }: { children: Snippet } = $props();
</script>

<a class="skip-link" href="#content">Skip to content</a>
<Header />
<main class="site-main" id="content">
	{@render children()}
</main>
