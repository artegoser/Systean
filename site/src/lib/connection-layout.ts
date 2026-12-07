export type Point = { x: number; y: number; radius?: number };
type Target = { operand: number; end: Point; top?: number };
type Anchor = { left: number; right: number; y: number };
type Space = { below: number; above?: { y: number; depth: number } };
type Route = Target & {
	startX: number;
	depth: number;
	endDepth: number;
	gutter: number | null;
	startRadius: number;
	gutterStartRadius: number;
	gutterEndRadius: number;
};

const cornerRadius = 2.5;
export const arrowheadHeight = 3;
const laneGap = 8;
const firstDepth = cornerRadius + arrowheadHeight + 0.5;
const maxDepth = firstDepth + 2 * laneGap;

function point({ x, y }: Point) {
	return `${x} ${y}`;
}

export function roundedPath(points: Point[]) {
	// Keep a short straight section between two corners, even on compact arrows.
	const sharedRadius = (length: number) => (length - Math.min(1, length / 3)) / 2;
	let path = `M ${point(points[0])}`;
	for (let index = 1; index < points.length - 1; index++) {
		const [before, bend, after] = points.slice(index - 1, index + 2);
		const turn =
			(bend.x - before.x) * (after.y - bend.y) - (bend.y - before.y) * (after.x - bend.x);
		const incoming = Math.hypot(before.x - bend.x, before.y - bend.y);
		const outgoing = Math.hypot(after.x - bend.x, after.y - bend.y);
		const radius = Math.min(
			bend.radius ?? cornerRadius,
			index === 1 ? incoming : sharedRadius(incoming),
			index === points.length - 2 ? outgoing : sharedRadius(outgoing)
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

function routeBelow(targets: Target[], anchor: Anchor, width: number, depth: number) {
	const center = (anchor.left + anchor.right) / 2;
	const routes = targets.map<Route>((target) => ({
		...target,
		startX: center,
		depth: firstDepth,
		endDepth: firstDepth,
		gutter: null,
		startRadius: cornerRadius,
		gutterStartRadius: cornerRadius,
		gutterEndRadius: cornerRadius
	}));
	const sameRow = routes.filter(({ end }) => Math.abs(end.y - anchor.y) < 1);
	const left = sameRow.filter(({ end }) => end.x < center).sort((a, b) => b.end.x - a.end.x);
	const right = sameRow.filter(({ end }) => end.x >= center).sort((a, b) => a.end.x - b.end.x);
	const above = routes
		.filter(({ end }) => end.y <= anchor.y - 1)
		.sort((a, b) => b.end.y - a.end.y || a.end.x - b.end.x);
	const below = routes
		.filter(({ end }) => end.y >= anchor.y + 1)
		.sort((a, b) => b.end.y - a.end.y || a.end.x - b.end.x);
	const rightward = [...right, ...above, ...below];
	const starts = [...left, ...rightward.slice().reverse()];
	const maxStack = Math.max(left.length, rightward.length);
	const maxGutters = Math.max(above.length, below.length);
	const startRoom = (anchor.right - anchor.left) / (starts.length + 1);
	const spacing = Math.min(
		laneGap,
		startRoom,
		maxStack > 1 ? (depth - firstDepth) / (maxStack - 1) : laneGap,
		maxGutters > 1 ? 8 / (maxGutters - 1) : laneGap
	);

	// Put the starts of longer routes outside the shorter routes they surround.
	for (const side of [left, rightward]) {
		side.forEach((route, index) => {
			route.depth = firstDepth + index * spacing;
			route.startRadius = cornerRadius + index * spacing;
		});
	}
	const startSpacing = spacing > 0 ? spacing : Math.min(laneGap, startRoom);
	starts.forEach((route, index) => {
		route.startX = center + (index - (starts.length - 1) / 2) * startSpacing;
	});

	// Upward and downward branches approach their destination rows from opposite directions.
	for (const group of [above, below]) {
		group.forEach((route, index) => {
			const track = group === above ? group.length - 1 - index : index;
			route.gutter = width - 4 - track * spacing;
			route.gutterStartRadius = cornerRadius + (group.length - 1 - track) * spacing;
			const peers = group.filter((peer) => Math.abs(peer.end.y - route.end.y) < 1);
			const arrival = peers.length - 1 - peers.indexOf(route);
			route.endDepth = firstDepth + arrival * spacing;
			route.gutterEndRadius =
				cornerRadius + (group === above ? peers.indexOf(route) : arrival) * spacing;
		});
	}

	return routes.map(
		({
			operand,
			end,
			startX,
			depth,
			endDepth,
			gutter,
			startRadius,
			gutterStartRadius,
			gutterEndRadius
		}) => {
			const startLane = anchor.y + depth;
			const points = [
				{ x: startX, y: anchor.y },
				{ x: startX, y: startLane, radius: startRadius }
			];
			let endLane = startLane;
			if (gutter !== null) {
				endLane = end.y + endDepth;
				points.push(
					{ x: gutter, y: startLane, radius: gutterStartRadius },
					{ x: gutter, y: endLane, radius: gutterEndRadius }
				);
			}
			const arrivalDepth = gutter === null ? depth : endDepth;
			points.push(
				{ x: end.x, y: endLane, radius: cornerRadius + arrivalDepth - firstDepth },
				{ x: end.x, y: end.y + arrowheadHeight }
			);
			return { operand, end, points, above: false };
		}
	);
}

export function routeOperands(targets: Target[], anchor: Anchor, width: number, space?: Space) {
	const belowDepth = Math.min(maxDepth, space?.below ?? maxDepth);
	const above = space?.above;
	const capacity = (depth: number) => Math.max(0, 1 + Math.floor((depth - firstDepth) / laneGap));
	const raised = new Set<Target>();
	if (above && capacity(above.depth)) {
		const center = (anchor.left + anchor.right) / 2;
		const onRow = (target: Target) => Math.abs(target.end.y - anchor.y) < 1;
		const rightward = (target: Target) => !onRow(target) || target.end.x >= center;
		for (const right of [false, true]) {
			const side = targets.filter((target) => rightward(target) === right);
			const excess = Math.min(capacity(above.depth), side.length - capacity(belowDepth));
			if (excess <= 0) continue;

			// Lift same-row arrows so the two sides can share the gutter-free lanes.
			side
				.filter(
					(target) =>
						onRow(target) && target.top !== undefined && Math.abs(target.top - above.y) < 1
				)
				.sort((a, b) => Math.abs(b.end.x - center) - Math.abs(a.end.x - center))
				.slice(0, excess)
				.forEach((target) => raised.add(target));
		}
	}

	const lower = routeBelow(
		targets.filter((target) => !raised.has(target)),
		anchor,
		width,
		Math.max(firstDepth, belowDepth)
	);
	if (!above || !raised.size) return lower;

	const reflect = (point: Point) => ({ ...point, y: -point.y });
	const upper = routeBelow(
		[...raised].map(({ operand, end, top }) => ({
			operand,
			end: { x: end.x, y: -(top ?? above.y) }
		})),
		{ ...anchor, y: -above.y },
		width,
		Math.min(maxDepth, above.depth)
	).map(({ operand, end, points }) => ({
		operand,
		end: reflect(end),
		points: points.map(reflect),
		above: true
	}));
	return [...lower, ...upper];
}
