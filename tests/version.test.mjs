import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

import {
  assertMatchingVersions,
  readVersions,
  workspaceVersion,
} from '../scripts/check-version.mjs';

function writeManifest(root, relative, version) {
  const path = join(root, relative);
  mkdirSync(join(path, '..'), { recursive: true });
  writeFileSync(path, `${JSON.stringify({ version }, null, 2)}\n`);
}

function createRoot(version, tauriVersion = version, cargoVersion = version) {
  const root = mkdtempSync(join(tmpdir(), 'vca-versao-'));
  writeFileSync(
    join(root, 'Cargo.toml'),
    `[workspace]\nresolver = "2"\n\n[workspace.package]\nversion = "${cargoVersion}"\n`,
  );
  writeManifest(root, 'apps/desktop/src-tauri/tauri.conf.json', tauriVersion);
  writeManifest(root, 'apps/desktop/package.json', version);
  writeManifest(root, 'extensions/vscode/package.json', version);
  return root;
}

test('a versão do workspace é lida apenas da seção correta', () => {
  assert.equal(
    workspaceVersion('version = "9.9.9"\n[workspace.package]\nversion = "1.2.3"\n'),
    '1.2.3',
  );
});

test('manifesto consistente é aceito', () => {
  const versions = readVersions(createRoot('1.2.3'));
  assert.deepEqual(versions, {
    cargo: '1.2.3',
    tauri: '1.2.3',
    desktop: '1.2.3',
    extension: '1.2.3',
  });
  assert.equal(assertMatchingVersions(versions), '1.2.3');
});

test('versão candidata é aceita em todos os manifestos', () => {
  const versions = readVersions(createRoot('0.6.0-rc.1'));
  assert.equal(assertMatchingVersions(versions), '0.6.0-rc.1');
});

test('versão divergente é rejeitada com todos os valores', () => {
  const versions = readVersions(createRoot('1.2.3', '1.2.4'));
  assert.throws(
    () => assertMatchingVersions(versions),
    /cargo=1\.2\.3, tauri=1\.2\.4, desktop=1\.2\.3, extension=1\.2\.3/,
  );
});
