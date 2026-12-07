<script lang="ts">
	import { tick } from 'svelte';
	import { cornerRadius, routeOperands, type Point } from '$lib/connection-layout';

	type Span = { left: number; right: number; top: number; bottom: number };
	type OperandPart = { operand: number; rows: Span[] };
	type Arrow = { operand?: number; path: string; tip: string };

	let {
		host,
		anchor,
		reference = false
	}: {
		host: HTMLElement | undefined;
		anchor: string | number | null;
		reference?: boolean;
	} = $props();
	let measured = $state.raw<{ anchor: string | number; arrows: Arrow[] }>();

	function point({ x, y }: Point) {
		return `${x} ${y}`;
	}

	function roundedPath(points: Point[]) {
		let path = `M ${point(points[0])}`;
		for (let index = 1; index < points.length - 1; index++) {
			const [before, bend, after] = points.slice(index - 1, index + 2);
			const turn =
				(bend.x - before.x) * (after.y - bend.y) - (bend.y - before.y) * (after.x - bend.x);
			const radius = Math.min(
				bend.radius ?? cornerRadius,
				Math.hypot(before.x - bend.x, before.y - bend.y) / (index === 1 ? 1 : 2),
				Math.hypot(after.x - bend.x, after.y - bend.y) / (index === points.length - 2 ? 1 : 2)
			);
			if (!turn || !radius) {
				path += ` L ${point(bend)}`;
				continue;
			}
			const toward = (next: Point) =>
				point({
					x: bend.x + Math.sign(next.x - bend.x) * radius,
					y: bend.y + Math.sign(next.y - bend.y) * radius
				});
			path += ` L ${toward(before)} A ${radius} ${radius} 0 0 ${Number(turn > 0)} ${toward(after)}`;
		}
		return `${path} L ${point(points[points.length - 1])}`;
	}

	function tip({ x, y }: Point, above = false) {
		return `M ${x} ${y} l -3 ${above ? -5 : 5} h 6 Z`;
	}

	function operandArrows(host: HTMLElement, useTop: boolean): Arrow[] {
		const tokens = [...host.querySelectorAll<HTMLButtonElement>('.analysis-token')];
		const active = tokens.filter((token) => token.classList.contains('active'));
		const anchor = active.find((token) => /\p{L}/u.test(token.textContent ?? '')) ?? active[0];
		if (!anchor) return [];

		const origin = host.getBoundingClientRect();
		const from = anchor.getBoundingClientRect();
		const parts: OperandPart[] = [];
		const bounds = tokens.map((token) => token.getBoundingClientRect());
		for (const [index, token] of tokens.entries()) {
			const operand = token.dataset.operand;
			if (operand === undefined) continue;

			let part = parts.at(-1);
			if (!part || token.previousElementSibling?.getAttribute('data-operand') !== operand) {
				part = { operand: Number(operand), rows: [] };
				parts.push(part);
			}
			const { left, right, top, bottom } = bounds[index];
			const lastRow = part.rows.at(-1);
			if (lastRow && Math.abs(lastRow.bottom - bottom) < 1) {
				lastRow.right = right;
			} else {
				part.rows.push({ left, right, top, bottom });
			}
		}

		const targets = parts.map(({ operand, rows }) => {
			// Wrapped text stays one part. Point to its widest stretch on the nearest row.
			const target = rows.reduce((best, run) => {
				const row = Math.abs(run.bottom - from.bottom);
				const bestRow = Math.abs(best.bottom - from.bottom);
				return row < bestRow - 1 ||
					(Math.abs(row - bestRow) < 1 && run.right - run.left > best.right - best.left)
					? run
					: best;
			});
			const onAnchorRow = Math.abs(target.bottom - from.bottom) < 1;
			const end = {
				x: (target.left + target.right) / 2 - origin.left,
				y: (onAnchorRow ? from.bottom : target.bottom) - origin.top + 2
			};
			return { operand, end, top: (onAnchorRow ? from.top : target.top) - origin.top - 2 };
		});
		const source = {
			left: from.left - origin.left,
			right: from.right - origin.left,
			y: from.bottom - origin.top + 2
		};
		const clearanceBelow = (bottom: number) =>
			bounds.reduce(
				(edge, rect) => (rect.top > bottom ? Math.min(edge, rect.top) : edge),
				origin.bottom
			) -
			bottom -
			3;
		const previousRowBottom = bounds.reduce(
			(edge, rect) => (rect.bottom < from.top ? Math.max(edge, rect.bottom) : edge),
			origin.top
		);
		const above = useTop
			? { y: from.top - origin.top - 2, depth: from.top - previousRowBottom - 3 }
			: undefined;
		const below = Math.min(
			clearanceBelow(from.bottom),
			...targets.map(({ end }) => clearanceBelow(end.y + origin.top - 2))
		);
		return routeOperands(targets, source, origin.width, { above, below }).map(
			({ operand, end, points, above }) => ({
				operand,
				path: roundedPath(points),
				tip: tip(end, above)
			})
		);
	}

	function referenceArrow(host: HTMLElement): Arrow[] {
		const current = host.querySelector('.token-line .analysis-token.active');
		const preview = host.querySelector('.reference-preview p');
		const target = [...(preview?.querySelector('mark')?.getClientRects() ?? [])].at(-1);
		if (!current || !preview || !target) return [];
		const origin = host.getBoundingClientRect();
		const from = current.getBoundingClientRect();
		const start = { x: from.left + from.width / 2 - origin.left, y: from.top - origin.top - 2 };
		const end = {
			x: target.left + target.width / 2 - origin.left,
			y: target.bottom - origin.top + 2
		};
		const lane = start.y - 6;
		const path = [start, { x: start.x, y: lane }];
		let destinationLane = lane;
		if (preview.getBoundingClientRect().bottom - target.bottom > 12) {
			const gutter = origin.width - 6;
			destinationLane = end.y + 6;
			path.push({ x: gutter, y: lane }, { x: gutter, y: destinationLane });
		}
		path.push({ x: end.x, y: destinationLane }, { x: end.x, y: end.y + 4 });
		return [{ path: roundedPath(path), tip: tip(end) }];
	}

	$effect(() => {
		const element = host;
		const currentAnchor = anchor;
		const showReference = reference;
		if (!element || currentAnchor === null) return;

		let cancelled = false;
		const update = () => {
			if (cancelled) return;
			const arrows = operandArrows(element, !showReference);
			if (showReference) arrows.push(...referenceArrow(element));
			measured = { anchor: currentAnchor, arrows };
		};
		const resize = new ResizeObserver(update);
		resize.observe(element);
		void tick().then(update);
		return () => {
			cancelled = true;
			resize.disconnect();
		};
	});
</script>

{#if anchor !== null && measured?.anchor === anchor && measured.arrows.length}
	{#key anchor}
		<svg class="connection-arrows" aria-hidden="true">
			{#each measured.arrows as arrow, index (index)}
				<g data-operand={arrow.operand}>
					<path class="connection-shaft" d={arrow.path} pathLength="1" />
					<path class="connection-tip" d={arrow.tip} />
				</g>
			{/each}
		</svg>
	{/key}
{/if}
