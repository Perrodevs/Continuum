import assert from 'node:assert/strict';
import test from 'node:test';
import { average } from './average.mts';
import type { Reading } from './average.mts';

test('averages accepted readings only', () => {
  const readings: Reading[] = [
    { value: 4, accepted: true },
    { value: 100, accepted: false },
    { value: -2, accepted: true },
  ];
  assert.equal(average(readings), 1);
});
test('reports empty data', () => assert.equal(average([]), null));
test('rejects nonfinite input', () => {
  assert.throws(() => average([{ value: NaN, accepted: true }]), TypeError);
});
