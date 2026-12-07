import assert from 'node:assert/strict';
import { test } from 'node:test';
import { arrowheadHeight, roundedPath, routeOperands } from '../src/lib/connection-layout.ts';

function assertDisjoint(routes) {
	const segments = routes.map(({ points }) => points.slice(1).map((end, i) => [points[i], end]));
	const separated = (a, b, axis) => {
		const [aMin, aMax] = [Math.min(a[0][axis], a[1][axis]), Math.max(a[0][axis], a[1][axis])];
		const [bMin, bMax] = [Math.min(b[0][axis], b[1][axis]), Math.max(b[0][axis], b[1][axis])];
		return aMax < bMin || bMax < aMin;
	};
	for (const [index, path] of segments.entries()) {
		for (const other of segments.slice(index + 1)) {
			for (const a of path) {
				for (const b of other) {
					assert.ok(separated(a, b, 'x') || separated(a, b, 'y'), JSON.stringify({ a, b }));
				}
			}
		}
	}
}

test('arrows to two targets on the same side nest without crossing', () => {
	const anchor = { left: 140, right: 210, y: 38 };
	for (const positions of [
		[65, 290, 440],
		[25, 100, 292]
	]) {
		const targets = positions.map((x, operand) => ({ operand, end: { x, y: anchor.y } }));
		const routes = routeOperands(targets, anchor, 500);
		assert.deepEqual(
			routes.map(({ end }) => end),
			targets.map(({ end }) => end)
		);
		assertDisjoint(routes);
	}
});

test('stacked arrows share the same spacing and center of curvature', () => {
	const anchor = { left: 140, right: 210, y: 38 };
	const targets = [270, 350, 440].map((x, operand) => ({ operand, end: { x, y: anchor.y } }));
	const routes = routeOperands(targets, anchor, 500);
	assert.deepEqual(
		routes.map(({ points }) => points[1].y - anchor.y),
		[6, 14, 22]
	);
	const bends = routes.map(({ points }) => points[1]);
	assert.deepEqual(
		bends.map(({ radius }) => radius),
		[2.5, 10.5, 18.5]
	);
	assert.deepEqual(
		bends.map(({ x, y, radius }) => [x + radius, y - radius]),
		[
			[185.5, 41.5],
			[185.5, 41.5],
			[185.5, 41.5]
		]
	);
	for (const { end, points } of routes) {
		const radii = [...roundedPath(points).matchAll(/ A ([\d.]+)/g)].map(([, r]) => Number(r));
		assert.deepEqual(radii, [points[1].radius, points[1].radius]);
		assert.deepEqual(points.at(-1), { x: end.x, y: end.y + arrowheadHeight });
	}
	assertDisjoint(routes);
});

test('a short arrow keeps equal bends and a straight section between them', () => {
	const [route] = routeOperands(
		[{ operand: 0, end: { x: 104, y: 30 } }],
		{ left: 92, right: 108, y: 30 },
		200
	);
	assert.equal(
		roundedPath(route.points),
		'M 100 30 L 100 34.5 A 1.5 1.5 0 0 0 101.5 36 L 102.5 36 A 1.5 1.5 0 0 0 104 34.5 L 104 33'
	);
});

test('a same-row arrow moves above when the lower lanes are full', () => {
	const anchor = { left: 140, right: 210, y: 38 };
	const targets = [270, 350, 440].map((x, operand) => ({
		operand,
		end: { x, y: anchor.y },
		top: 12
	}));
	const routes = routeOperands(targets, anchor, 500, { below: 16, above: { y: 12, depth: 10 } });
	assert.deepEqual(
		routes.map(({ above }) => above),
		[false, false, true]
	);
	assert.equal(routes[2].points[0].y, 12);
	assert.equal(routes[2].points[1].y, 6);
	assertDisjoint(routes);
});

test('wrapped arrows follow separate lanes on both sides of the source row', () => {
	const anchor = { left: 120, right: 168, y: 130 };
	const targets = [
		{ x: 120, y: 30 },
		{ x: 120, y: 80 },
		{ x: 260, y: 80 },
		{ x: 55, y: 130 },
		{ x: 218, y: 130 },
		{ x: 120, y: 180 },
		{ x: 260, y: 180 },
		{ x: 120, y: 230 }
	].map((end, operand) => ({ operand, end }));
	assertDisjoint(routeOperands(targets, anchor, 360));
});
