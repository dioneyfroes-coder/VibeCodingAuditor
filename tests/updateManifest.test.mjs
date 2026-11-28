import assert from 'node:assert/strict';
import { mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';

import { buildManifest, parseArguments } from '../scripts/build-update-manifest.mjs';

test('manifesto aponta somente para o instalador Windows assinado', () => {
  const manifest = buildManifest({
    version: '0.6.0-rc.2',
    signature: 'dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZToxMjM=\n',
    url: 'https://github.com/user/repo/releases/download/v0.6.0-rc.2/setup.exe',
    notes: 'Notas da versão',
    pubDate: '2026-11-28T12:00:00.000Z',
  });

  assert.equal(manifest.version, '0.6.0-rc.2');
  assert.equal(manifest.notes, 'Notas da versão');
  assert.equal(manifest.pub_date, '2026-11-28T12:00:00.000Z');
  assert.deepEqual(Object.keys(manifest.platforms), ['windows-x86_64']);
  assert.equal(manifest.platforms['windows-x86_64'].signature, 'dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZToxMjM=');
  assert.match(manifest.platforms['windows-x86_64'].url, /^https:\/\//);
});

test('manifesto rejeita versão, URL ou assinatura inválidos', () => {
  const valid = {
    version: '0.6.0-rc.2',
    signature: 'abc',
    url: 'https://example.test/setup.exe',
  };
  assert.throws(() => buildManifest({ ...valid, version: 'rc.2' }), /versão inválida/);
  assert.throws(() => buildManifest({ ...valid, url: 'http://example.test/setup.exe' }), /HTTPS/);
  assert.throws(() => buildManifest({ ...valid, signature: '  \n' }), /assinatura.*vazia/);
  assert.throws(() => buildManifest({ ...valid, pubDate: 'ontem' }), /data de publicação inválida/);
});

test('argumentos nomeados exigem valores e só aceitam opções conhecidas', () => {
  assert.deepEqual(
    parseArguments([
      '--version',
      '0.6.0-rc.2',
      '--signature',
      'setup.exe.sig',
      '--url',
      'https://example.test/setup.exe',
      '--output',
      'latest.json',
    ]),
    {
      version: '0.6.0-rc.2',
      signature: 'setup.exe.sig',
      url: 'https://example.test/setup.exe',
      output: 'latest.json',
    },
  );
  assert.throws(() => parseArguments(['--version']), /valor ausente/);
  assert.throws(() => parseArguments(['--extra', 'x']), /argumento desconhecido/);
  assert.throws(
    () =>
      parseArguments([
        '--version',
        '1.0.0',
        '--signature',
        'setup.exe.sig',
        '--url',
        'https://example.test/setup.exe',
      ]),
    /output/,
  );
});

test('o gerador grava JSON com a assinatura lida do arquivo .sig', async () => {
  const directory = await mkdtemp(path.join(tmpdir(), 'vca-update-manifest-'));
  const signaturePath = path.join(directory, 'setup.exe.sig');
  const output = path.join(directory, 'latest.json');
  await writeFile(signaturePath, 'assinatura-de-teste\n', 'utf8');

  const { spawn } = await import('node:child_process');
  await new Promise((resolve, reject) => {
    const child = spawn(process.execPath, [
      path.resolve('scripts/build-update-manifest.mjs'),
      '--version',
      '0.6.0-rc.2',
      '--signature',
      signaturePath,
      '--url',
      'https://example.test/setup.exe',
      '--output',
      output,
      '--pub-date',
      '2026-11-28T12:00:00.000Z',
    ]);
    let stderr = '';
    child.stderr.on('data', (chunk) => {
      stderr += chunk;
    });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code === 0) resolve();
      else reject(new Error(`gerador saiu com ${code}: ${stderr}`));
    });
  });

  const manifest = JSON.parse(await readFile(output, 'utf8'));
  assert.equal(manifest.platforms['windows-x86_64'].signature, 'assinatura-de-teste');
});
