import assert from "node:assert/strict";
import test from "node:test";
import { exampleScene, parseVisualScene, visualLayout } from "../src/visualScene.ts";

test("visual scenes round trip with directed relationships and visible step focus", () => {
  const scene = parseVisualScene(JSON.stringify(exampleScene));
  assert.deepEqual(scene, exampleScene);
  const { nodes, edges } = visualLayout(scene.steps[1]);
  assert.equal(nodes[2].highlighted, true);
  assert.ok(nodes[0].x < nodes[1].x && nodes[1].x < nodes[2].x);
  assert.deepEqual(edges.map(({ from, to }) => [from, to]), [[1, 2]]);
  assert.ok(edges[0].points[0] < edges[0].points[2]);
  const reciprocal = visualLayout({ caption: "Request and reply", nodes: ["A", "B"], links: [[0, 1], [1, 0]] });
  assert.notEqual(reciprocal.edges[0].points[1], reciprocal.edges[1].points[1]);
});

test("visual scenes reject arbitrary properties, invalid links and oversized steps", () => {
  const step = { caption: "Find the next value", nodes: ["A", "B"], links: [[0, 1]] };
  const scene = { version: 1, title: "Example", steps: [step] };
  for (const candidate of [
    { ...scene, format: "html" },
    { ...scene, steps: [{ ...step, script: "alert(1)" }] },
    { ...scene, steps: [{ ...step, links: [[0, 9]] }] },
    { ...scene, steps: [{ ...step, links: [[0, 0]] }] },
    { ...scene, steps: [{ ...step, links: [[0, 1], [0, 1]] }] },
    { ...scene, steps: [{ ...step, focus: "0" }] },
    { ...scene, steps: [{ ...step, nodes: ["A", "B", "C", "D", "E"] }] },
    { ...scene, steps: [{ ...step, caption: "a".repeat(221) }] },
    { ...scene, title: "\u202eno" },
    { ...scene, steps: Array.from({ length: 7 }, () => step) },
  ]) assert.equal(parseVisualScene(JSON.stringify(candidate)), null);
  assert.equal(parseVisualScene(" ".repeat(6001)), null);
  assert.equal(parseVisualScene('{"version":1'), null);
});
