export function normalize(values) {
  if (!Array.isArray(values) || !values.every(Number.isFinite)) {
    throw new TypeError('Expected finite numeric values');
  }
  if (values.length === 0) return [];
  const min = Math.min(...values);
  const span = Math.max(...values) - min;
  return values.map(value => span === 0 ? 0 : (value - min) / span);
}
