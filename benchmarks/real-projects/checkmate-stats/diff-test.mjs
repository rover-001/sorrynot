// Differential property test comparing real checkmate/benchmarks/stats.mjs::computeMedian
// against the Lean 4 model `computeMedian2` (2 * median over sorted integers).
import assert from "node:assert/strict";
import { computeMedian } from "/home/rover/Projects/checkmate/benchmarks/stats.mjs";

function modelMedian2(nums) {
  if (!nums || nums.length === 0) return null;
  const sorted = [...nums].sort((a, b) => a - b);
  const n = sorted.length;
  const mid = Math.floor(n / 2);
  if (n % 2 === 1) return 2 * sorted[mid];
  return sorted[mid - 1] + sorted[mid];
}

// Deterministic LCG so any counterexample is replayable
let seed = 0x5f3759df;
function randInt(min, max) {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return min + (seed % (max - min + 1));
}

const TRIALS = 10_000;
const t0 = performance.now();

// Edge cases
assert.equal(computeMedian([]), null);
assert.equal(modelMedian2([]), null);
assert.equal(computeMedian([42]) * 2, modelMedian2([42]));
assert.equal(computeMedian([-5, 5]) * 2, modelMedian2([-5, 5]));
assert.equal(computeMedian([1, 1, 1, 1]) * 2, modelMedian2([1, 1, 1, 1]));

for (let i = 0; i < TRIALS; i++) {
  const len = randInt(0, 50);
  const arr = Array.from({ length: len }, () => randInt(-1_000_000, 1_000_000));
  const actual = computeMedian(arr);
  const expected2 = modelMedian2(arr);
  if (expected2 === null) {
    assert.equal(actual, null, `trial ${i}: expected null for empty array`);
  } else {
    assert.equal(
      actual * 2,
      expected2,
      `trial ${i}: mismatch for ${JSON.stringify(arr)}`
    );
  }
}

const elapsedMs = (performance.now() - t0).toFixed(1);
console.log(`PASS: ${TRIALS} differential tests + 5 edge cases matched in ${elapsedMs} ms`);
