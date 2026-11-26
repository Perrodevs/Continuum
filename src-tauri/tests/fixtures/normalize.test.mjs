import assert from 'node:assert/strict';
import { accessSync, constants, existsSync, readdirSync } from 'node:fs';
import test from 'node:test';
import { normalize } from './normalize.mjs';

test('normalizes negatives and preserves order', () => assert.deepEqual(normalize([2,-2,0]), [1,0,0.5]));
test('handles empty and constant input', () => {
  assert.deepEqual(normalize([]), []);
  assert.deepEqual(normalize([3,3]), [0,0]);
});
test('rejects nonfinite and nonarray input', () => {
  assert.throws(() => normalize([Infinity]), TypeError);
  assert.throws(() => normalize('3'), TypeError);
});
test('node runs unprivileged with no host inputs or writable source', () => {
  assert.equal(process.getuid(), 65534);
  assert.deepEqual(readdirSync('/sys/class/net'), ['lo']);
  assert.equal(process.env.SSH_AUTH_SOCK, undefined);
  for (const path of ['/Users','/run/host','/var/run/docker.sock']) assert.equal(existsSync(path),false);
  assert.throws(() => accessSync('/workspace/normalize.mjs',constants.W_OK));
  assert.throws(() => accessSync('/dev/hvc0',constants.W_OK));
});
