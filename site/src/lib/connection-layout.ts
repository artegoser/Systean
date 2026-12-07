export type Point = { x: number; y: number };
type Target = { operand: number; end: Point; top?: number };
type Anchor = { left: number; right: number; y: number };
type Space = { below: number; above?: { y: number; depth: number } };
type Route = Target & {
	startX: number;
	depth: number;
	endDepth: number;
	gutter: number | null;
};

const firstDepth = 7;
const laneGap = 5;
const maxDepth = firstDepth + 2 * laneGap;

function laneDepth(index: number, count: number, depth: number) {
	return firstDepth + index * Math.min(laneGap, (depth - firstDepth) / Math.max(1, count - 1));
}

function routeBelow(targets: Target[], anchor: Anchor, width: number, depth: number) {
	const center = (anchor.left + anchor.right) / 2;
	const routes = targets.map<Route>((target) => ({
		...target,
		startX: center,
		depth: firstDepth,
		endDepth: firstDepth,
		gutter: null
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

	// Put the starts of longer routes outside the shorter routes they surround.
	for (const side of [left, rightward]) {
		side.forEach((route, index) => {
			route.depth = laneDepth(index, side.length, depth);
		});
	}
	const starts = [...left, ...rightward.slice().reverse()];
	starts.forEach((route, index) => {
		route.startX = anchor.left + ((anchor.right - anchor.left) * (index + 1)) / (starts.length + 1);
	});

	// Upward and downward branches approach their destination rows from opposite directions.
	for (const group of [above, below]) {
		group.forEach((route, index) => {
			const track = group === above ? group.length - 1 - index : index;
			route.gutter = width - 4 - track * Math.min(4, 8 / Math.max(1, group.length - 1));
			const peers = group.filter((peer) => Math.abs(peer.end.y - route.end.y) < 1);
			route.endDepth = laneDepth(peers.length - 1 - peers.indexOf(route), peers.length, depth);
		});
	}

	return routes.map(({ operand, end, startX, depth, endDepth, gutter }) => {
		const startLane = anchor.y + depth;
		const points = [
			{ x: startX, y: anchor.y },
			{ x: startX, y: startLane }
		];
		let endLane = startLane;
		if (gutter !== null) {
			endLane = end.y + endDepth;
			points.push({ x: gutter, y: startLane }, { x: gutter, y: endLane });
		}
		points.push({ x: end.x, y: endLane }, { x: end.x, y: end.y + 4 });
		return { operand, end, points, above: false };
	});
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

	const reflect = ({ x, y }: Point) => ({ x, y: -y });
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
