<script lang="ts">
	import type { Letter } from '#lib/types.js';
	let { letter }: { letter: Letter } = $props();
</script>

<div
	class={{ letter: true, 'letter-vowel': letter._type === 'vowel' }}
	aria-label={`${letter.symbol}, ${letter._type}, /${letter.pronunciation}/`}
>
	<strong>{letter.symbol.toUpperCase()}{letter.symbol}</strong>
	<span class="phonemes">/{letter.pronunciation}/</span>
</div>
