export const LEXICON_MODES = ["singularity", "infinity", "wave", "void"] as const;
export type LexiconMode = (typeof LEXICON_MODES)[number];

export const LEXICON_COLUMNS = 60;
export const LEXICON_ROWS = 22;
export const LEXICON_FRAME_MS = 50;

const TURN = 2 * Math.PI;
const GLYPHS = " .:-=+*#%@";

function bound(value: number, min = 0, max = 1) {
  return Number.isFinite(value) ? Math.min(max, Math.max(min, value)) : min;
}

export function lexiconSpeed(value: number): number {
  return bound(value, 0, 2);
}

export function canAnimateLexicon(state: {
  enabled: boolean;
  reducedMotion: boolean;
  documentVisible: boolean;
  windowFocused: boolean;
  inView: boolean;
}): boolean {
  return state.enabled && !state.reducedMotion && state.documentVisible
    && state.windowFocused && state.inView;
}

function halo(distance: number, width: number) {
  const edge = Math.max(0, 1 - Math.abs(distance) / width);
  return edge * edge;
}

function singularity(x: number, y: number, phase: number) {
  const distance = Math.hypot(x, y);
  if (distance < 0.29) return 0;
  const angle = Math.atan2(y, x);
  const core = halo(distance - 0.56, 0.19) * (0.8 + 0.28 * Math.cos(angle + phase));
  const spiral = Math.max(0, Math.cos(2 * angle + 14 * distance - phase)) ** 3;
  const disk = Math.hypot(x * 0.84, (y - 0.15 * x * Math.cos(phase)) * 3.7);
  return core + 0.65 * spiral * halo(distance - 0.68, 0.40)
    + 0.80 * halo(disk - 0.94, 0.18);
}

function infinity(x: number, y: number, phase: number) {
  const u = Math.abs(x) / 1.18;
  const drift = 0.09 * x * Math.sin(phase);
  const height = Math.abs(y - drift);
  const curveHeight = 1.08 * u * Math.sqrt(Math.max(0, 1 - u * u));
  const vertical = u > 1
    ? Math.hypot((u - 1) * 1.18, height)
    : Math.abs(height - curveHeight);
  // Find both points at this height. Sampling the vertical and horizontal
  // intersections keeps loop caps round even where the slope is near vertical.
  const h = height / 0.54;
  const span = Math.sqrt(Math.max(0, 1 - h * h));
  const inside = 1.18 * Math.sqrt((1 - span) / 2);
  const outside = 1.18 * Math.sqrt((1 + span) / 2);
  const horizontal = Math.hypot(
    Math.min(Math.abs(Math.abs(x) - inside), Math.abs(Math.abs(x) - outside)),
    Math.max(0, height - 0.54),
  );
  const distance = Math.min(vertical, horizontal);
  const crest = 0.82 + 0.21 * Math.cos(5 * x + 4 * y - phase);
  return crest * halo(distance, 0.18) + 0.25 * halo(distance, 0.28);
}

function wave(x: number, y: number, phase: number) {
  const taper = bound((1.47 - Math.abs(x)) / 0.34);
  const front = 0.43 * Math.sin(3.1 * x - phase);
  const middle = 0.35 * Math.sin(3.1 * x - phase + 0.92) - 0.24;
  const back = 0.33 * Math.sin(3.1 * x - phase - 0.83) + 0.24;
  return taper * (1.08 * halo(y - front, 0.20)
    + 0.55 * halo(y - middle, 0.20) + 0.44 * halo(y - back, 0.19));
}

function voidField(x: number, y: number, phase: number) {
  const a = x + 0.28 * y;
  const distance = Math.hypot(a * 1.04, y * 1.92);
  if (distance < 0.73) return 0;
  const angle = Math.atan2(y, a);
  const arc = 0.34 + 0.72 * Math.max(0, Math.cos(3 * angle + phase));
  const rim = halo(distance - (1.04 + 0.048 * Math.sin(4 * angle + phase)), 0.24);
  const rimEdge = halo(distance - 1.28, 0.24) * (0.16 + 0.32 * Math.max(0, Math.sin(5 * angle - phase)));
  return rim * arc + rimEdge;
}

const fields = { singularity, infinity, wave, void: voidField } satisfies Record<
  LexiconMode, (x: number, y: number, phase: number) => number
>;

/** A fixed-size ASCII frame. Its density carries purely visual shading. */
export function renderLexiconFrame(mode: LexiconMode, elapsed: number, intensity = 0): string {
  const field = fields[mode];
  const phase = Number.isFinite(elapsed) ? (elapsed / 3) % TURN : 0;
  const brightness = 0.79 + 0.21 * bound(intensity);
  const rows: string[] = [];
  for (let row = 0; row < LEXICON_ROWS; row += 1) {
    let line = "";
    const y = (row - (LEXICON_ROWS - 1) / 2) / 11;
    for (let column = 0; column < LEXICON_COLUMNS; column += 1) {
      const x = (column - (LEXICON_COLUMNS - 1) / 2) / 20;
      const level = bound(field(x, y, phase) * brightness);
      line += GLYPHS[Math.round(level * (GLYPHS.length - 1))];
    }
    rows.push(line);
  }
  return rows.join("\n");
}

export const LEXICON_PERIOD = 3 * TURN;
