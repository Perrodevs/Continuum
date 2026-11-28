import assert from "node:assert/strict";
import test from "node:test";
import {
  canAnimateLexicon, lexiconSpeed, LEXICON_COLUMNS, LEXICON_FRAME_MS, LEXICON_MODES,
  LEXICON_PERIOD, LEXICON_ROWS, renderLexiconFrame,
} from "../src/lexiconView.ts";

test("Each mode renders a distinct, deterministic and fixed-size ASCII shape", () => {
  const frames = LEXICON_MODES.map((mode) => renderLexiconFrame(mode, 0, 0.5));
  assert.equal(new Set(frames).size, LEXICON_MODES.length);
  for (const [index, frame] of frames.entries()) {
    const mode = LEXICON_MODES[index];
    assert.equal(frame, renderLexiconFrame(mode, 0, 0.5));
    assert.equal(frame, renderLexiconFrame(mode, LEXICON_PERIOD, 0.5));
    assert.notEqual(frame, renderLexiconFrame(mode, 3, 0.5));
    assert.ok(frame.length <= 1400);
    const rows = frame.split("\n");
    assert.equal(rows.length, LEXICON_ROWS);
    for (const row of rows) {
      assert.equal(row.length, LEXICON_COLUMNS);
      assert.match(row, /^[ .:\-=+*#%@]+$/);
    }
    assert.ok(frame.replace(/\s/g, "").length > 20);
  }
});

test("Every hidden, unfocused, disabled and reduced-motion branch stops animation", () => {
  const visible = {
    enabled: true, reducedMotion: false, documentVisible: true, windowFocused: true, inView: true,
  };
  assert.equal(canAnimateLexicon(visible), true);
  for (const key of Object.keys(visible)) {
    assert.equal(canAnimateLexicon({ ...visible, [key]: !visible[key] }), false, key);
  }
  assert.equal(lexiconSpeed(-1), 0);
  assert.equal(lexiconSpeed(NaN), 0);
  assert.equal(lexiconSpeed(1.25), 1.25);
  assert.equal(lexiconSpeed(4), 2);
  assert.ok(LEXICON_FRAME_MS >= 1000 / 20);
});

test("Intensity is bounded and invalid phase input still produces a stationary frame", () => {
  assert.equal(renderLexiconFrame("wave", NaN, -1), renderLexiconFrame("wave", 0, 0));
  assert.equal(renderLexiconFrame("wave", 0, 20), renderLexiconFrame("wave", 0, 1));
  assert.notEqual(renderLexiconFrame("wave", 0, 0), renderLexiconFrame("wave", 0, 1));
});
