<script lang="ts">
	import { asset, resolve } from '$app/paths';
	import { page } from '$app/state';

	const sections = [
		{ name: 'About', link: '/' },
		{ name: 'Learn', link: '/learn' },
		{ name: 'Alphabet', link: '/alphabet' },
		{ name: 'Dictionary', link: '/dictionary' },
		{ name: 'Workbench', link: '/analyzer' }
	] as const;

	let scrollY = $state(0);
	let menu: HTMLDetailsElement;
	const anim = $derived(Math.min(scrollY / 150, 1));

	function closeMenu() {
		if (menu) menu.open = false;
	}

	function closeOnEscape(event: KeyboardEvent) {
		if (menu?.open && event.key === 'Escape') {
			closeMenu();
			menu.querySelector('summary')?.focus();
		}
	}

	function closeOutside(event: PointerEvent) {
		if (menu?.open && event.target instanceof Node && !menu.contains(event.target)) {
			closeMenu();
		}
	}
</script>

<svelte:window bind:scrollY onkeydown={closeOnEscape} onpointerdown={closeOutside} />

{#snippet navigation()}
	{#each sections as section (section.link)}
		<a
			class="section-link{page.url.pathname === section.link ? ' active' : ''}"
			href={resolve(section.link)}
			aria-current={page.url.pathname === section.link ? 'page' : undefined}
			onclick={closeMenu}
		>
			{section.name}
		</a>
	{/each}
{/snippet}

<nav
	aria-label="Main navigation"
	class="header"
	style="--header-bg: rgba(0, 0, 0, {Math.max(anim, 0.4)}); --header-padding: {2 -
		1.2 * anim}rem; -webkit-backdrop-filter: blur({12 * anim}px); backdrop-filter: blur({12 *
		anim}px)"
>
	<div class="header-desktop">{@render navigation()}</div>
	<div class="header-mobile">
		<a class="header-brand" href={resolve('/')} onclick={closeMenu}>
			<img src={asset('systean-logo.png')} alt="" width="28" height="28" />
			Systean
		</a>
		<details class="header-menu" bind:this={menu}>
			<summary>Menu</summary>
			<div class="header-menu-links">{@render navigation()}</div>
		</details>
	</div>
</nav>
