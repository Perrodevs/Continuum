export type Reading = { value: number; accepted: boolean };

export function average(readings: readonly Reading[]): number | null {
  const accepted = readings.filter(reading => reading.accepted);
  if (!accepted.length) return null;
  if (accepted.some(reading => !Number.isFinite(reading.value))) {
    throw new TypeError('Expected a finite reading');
  }
  return accepted.reduce((sum, reading) => sum + reading.value, 0) / accepted.length;
}
