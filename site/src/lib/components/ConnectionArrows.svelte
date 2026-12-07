<script lang="ts">
	import { tick } from 'svelte';

	type Point = { x: number; y: number };
	type Span = { left: number; right: number; bottom: number };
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
			const radius = Math.min(
				2.5,
				Math.hypot(before.x - bend.x, before.y - bend.y) / 2,
				Math.hypot(after.x - bend.x, after.y - bend.y) / 2
			);
			const toward = (next: Point) =>
				point({
					x: bend.x + Math.sign(next.x - bend.x) * radius,
					y: bend.y + Math.sign(next.y - bend.y) * radius
				});
			path += ` L ${toward(before)} Q ${point(bend)} ${toward(after)}`;
		}
		return `${path} L ${point(points[points.length - 1])}`;
	}

	function tip({ x, y }: Point) {
		return `M ${x} ${y} l -3 5 h 6 Z`;
	}

	function operandArrows(host: HTMLElement): Arrow[] {
		const tokens = [...host.querySelectorAll<HTMLButtonElement>('.analysis-token')];
		const active = tokens.filter((token) => token.classList.contains('active'));
		const anchor = active.find((token) => /\p{L}/u.test(token.textContent ?? '')) ?? active[0];
		if (!anchor) return [];

		const origin = host.getBoundingClientRect();
		const from = anchor.getBoundingClientRect();
		const parts: OperandPart[] = [];
		for (const token of tokens) {
			const operand = token.dataset.operand;
			if (operand === undefined) continue;

			let part = parts.at(-1);
			if (!part || token.previousElementSibling?.getAttribute('data-operand') !== operand) {
				part = { operand: Number(operand), rows: [] };
				parts.push(part);
			}
			const { left, right, bottom } = token.getBoundingClientRect();
			const lastRow = part.rows.at(-1);
			if (lastRow && Math.abs(lastRow.bottom - bottom) < 1) {
				lastRow.right = right;
			} else {
				part.rows.push({ left, right, bottom });
			}
		}

		return parts.map(({ operand, rows }, index) => {
			// Wrapped text stays one part. Point to its widest stretch on the nearest row.
			const target = rows.reduce((best, run) => {
				const row = Math.abs(run.bottom - from.bottom);
				const bestRow = Math.abs(best.bottom - from.bottom);
				return row < bestRow - 1 ||
					(Math.abs(row - bestRow) < 1 && run.right - run.left > best.right - best.left)
					? run
					: best;
			});
			const start = {
				x: from.left + (from.width * (index + 1)) / (parts.length + 1) - origin.left,
				y: from.bottom - origin.top + 2
			};
			const end = {
				x: (target.left + target.right) / 2 - origin.left,
				y: target.bottom - origin.top + 2
			};
			const depth = 7 + (index % 3) * 3;
			const path = [start, { x: start.x, y: start.y + depth }];
			if (Math.abs(start.y - end.y) >= 1) {
				// Route across rows in the gutter, clear of the text.
				const gutter = origin.width - 4 - (index % 3) * 4;
				path.push({ x: gutter, y: start.y + depth }, { x: gutter, y: end.y + depth });
			}
			path.push({ x: end.x, y: end.y + depth }, { x: end.x, y: end.y + 4 });
			return { operand, path: roundedPath(path), tip: tip(end) };
		});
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
			const arrows = operandArrows(element);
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
