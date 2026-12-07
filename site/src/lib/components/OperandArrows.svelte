<script lang="ts">
	import { tick } from 'svelte';

	const sides = ['operand-first', 'operand-second'] as const;
	type Side = (typeof sides)[number];
	type Arrow = { side: Side; path: string; tip: string };

	let { line, operator }: { line: HTMLElement | undefined; operator: number | null } = $props();
	let measured = $state.raw<{ operator: number; arrows: Arrow[] }>();

	function measure(line: HTMLElement) {
		const anchors = [...line.querySelectorAll<HTMLButtonElement>('.analysis-token.active')];
		const anchor = anchors.find((button) => /\p{L}/u.test(button.textContent ?? '')) ?? anchors[0];
		if (!anchor) return [];

		const origin = line.getBoundingClientRect();
		const center = (rect: DOMRect) => rect.left + rect.width / 2 - origin.left;
		const from = anchor.getBoundingClientRect();
		const x = center(from);

		return sides.flatMap((side, index) => {
			const targets = [...line.querySelectorAll<HTMLButtonElement>(`.analysis-token.${side}`)];
			const rects = targets.map((button) => button.getBoundingClientRect());
			const sameRow = rects.filter((rect) => rect.top === from.top);
			const nearest = rects.at(index === 0 ? -1 : 0);
			if (!nearest) return [];
			const end = sameRow.length
				? (sameRow[0].left + sameRow[sameRow.length - 1].right) / 2 - origin.left
				: center(nearest);
			const depth = index === 0 ? 13 : 10;
			return [
				{
					side,
					path: `M ${x} 1 C ${x} ${depth}, ${end} ${depth}, ${end} 2`,
					tip: `M ${end - 3} 5 L ${end} 2 L ${end + 3} 5`
				}
			];
		});
	}

	$effect(() => {
		const currentLine = line;
		const currentOperator = operator;
		if (!currentLine || currentOperator === null) return;

		let cancelled = false;
		const update = () => {
			if (cancelled) return;
			measured = { operator: currentOperator, arrows: measure(currentLine) };
		};
		const resize = new ResizeObserver(update);
		resize.observe(currentLine);
		void tick().then(update);
		return () => {
			cancelled = true;
			resize.disconnect();
		};
	});
</script>

{#if operator !== null && measured?.operator === operator && measured.arrows.length}
	{#key operator}
		<svg class="operand-arrows" aria-hidden="true">
			{#each measured.arrows as arrow (arrow.side)}
				<g class={arrow.side}>
					<path class="operand-arrow-shaft" d={arrow.path} pathLength="1" />
					<path class="operand-arrow-tip" d={arrow.tip} />
				</g>
			{/each}
		</svg>
	{/key}
{/if}
