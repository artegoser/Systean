<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';

	const sections = [
		{ name: 'About', link: '/' },
		{ name: 'Learn', link: '/learn' },
		{ name: 'Alphabet', link: '/alphabet' },
		{ name: 'Dictionary', link: '/dictionary' },
		{ name: 'Workbench', link: '/analyzer' }
	] as const;

	let scrollY = $state(0);
	const anim = $derived(Math.min(scrollY / 150, 1));
</script>

<svelte:window bind:scrollY />

<nav
	aria-label="Main navigation"
	class="header z-50"
	style="background-color: rgba(0, 0, 0, {Math.max(anim, 0.4)}); --header-padding: {2 -
		1.2 * anim}rem; -webkit-backdrop-filter: blur({12 * anim}px); backdrop-filter: blur({12 *
		anim}px)"
>
	{#each sections as section (section.link)}
		<a
			class="section-link{page.url.pathname === section.link ? ' active' : ''}"
			href={resolve(section.link)}
			aria-current={page.url.pathname === section.link ? 'page' : undefined}
		>
			{section.name}
		</a>
	{/each}
</nav>
