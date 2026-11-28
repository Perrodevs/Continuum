export type VisualStep = {
  caption: string;
  nodes: string[];
  links: [number, number][];
  focus?: number;
};

export type VisualScene = { version: 1; title: string; steps: VisualStep[] };

const validText = (value: unknown, max: number): value is string =>
  typeof value === "string" && value.trim().length > 0 && value.length <= max && !/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/u.test(value);

function fields(value: unknown, allowed: string[]): value is Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    && Object.keys(value).every(key => allowed.includes(key));
}

export function parseVisualScene(source: string): VisualScene | null {
  if (source.length > 6_000) return null;
  let value: unknown;
  try { value = JSON.parse(source); } catch { return null; }
  if (!fields(value, ["version", "title", "steps"]) || value.version !== 1 || !validText(value.title, 90)
    || !Array.isArray(value.steps) || value.steps.length < 1 || value.steps.length > 6) return null;
  const steps: VisualStep[] = [];
  for (const candidate of value.steps) {
    if (!fields(candidate, ["caption", "nodes", "links", "focus"]) || !validText(candidate.caption, 220)
      || !Array.isArray(candidate.nodes) || candidate.nodes.length < 1 || candidate.nodes.length > 4
      || !candidate.nodes.every(label => validText(label, 30))
      || !Array.isArray(candidate.links) || candidate.links.length > 4) return null;
    const nodes: string[] = candidate.nodes;
    const index = (item: unknown): item is number =>
      typeof item === "number" && Number.isInteger(item) && item >= 0 && item < nodes.length;
    const links: VisualStep["links"] = [];
    for (const link of candidate.links) {
      if (!Array.isArray(link) || link.length !== 2 || !index(link[0]) || !index(link[1])
        || link[0] === link[1] || links.some(([from, to]) => from === link[0] && to === link[1])) return null;
      links.push([link[0], link[1]]);
    }
    if (candidate.focus !== undefined && !index(candidate.focus)) return null;
    steps.push({ caption: candidate.caption, nodes, links, focus: candidate.focus as number | undefined });
  }
  return { version: 1, title: value.title, steps };
}

export const visualSize = { width: 640, height: 150, box: 128, y: 88 };

export function visualLayout(step: VisualStep) {
  const { width, box, y } = visualSize;
  const nodes = step.nodes.map((label, index) => ({
    label, index, x: ((index + 0.5) * width) / step.nodes.length, highlighted: index === step.focus,
  }));
  const edges = step.links.map(([from, to], lane) => {
    const start = nodes[from].x;
    const end = nodes[to].x;
    const direction = Math.sign(end - start);
    const x1 = start + direction * box / 2;
    const x2 = end - direction * box / 2;
    const level = 15 + lane * 9;
    const baseline = step.links.some(([a, b]) => a === to && b === from) ? y - 7 * direction : y;
    return { from, to, points: Math.abs(from - to) === 1
      ? [x1, baseline, x2, baseline]
      : [start, y - 24, start, level, end, level, end, y - 24] };
  });
  return { nodes, edges };
}

export const exampleScene: VisualScene = {
  version: 1,
  title: "How a local chat works",
  steps: [
    { caption: "Write a message. Continuum prepares the request on your Mac.", nodes: ["Your message", "Continuum", "Local model"], links: [[0, 1]], focus: 0 },
    { caption: "Continuum sends the request to your local model server.", nodes: ["Your message", "Continuum", "Local model"], links: [[1, 2]], focus: 2 },
    { caption: "The model generates a reply and Continuum shows it in Chat.", nodes: ["Local model", "Continuum", "Your reply"], links: [[0, 1], [1, 2]], focus: 2 },
  ],
};
