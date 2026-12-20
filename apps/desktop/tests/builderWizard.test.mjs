import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import test from 'node:test';

import BuilderWizard from '../out/BuilderWizard.js';

test('o fonte do assistente conserva acentuação UTF-8 sem mojibake', () => {
  const source = readFileSync(new URL('../src/BuilderWizard.tsx', import.meta.url), 'utf8');

  for (const marker of ['├', '┬', '│', '║', 'ÔÇ', 'â€', 'ï¿½', 'Ã', 'Â', '\ufffd']) {
    assert.ok(!source.includes(marker), `marcador de mojibake presente: ${marker}`);
  }
  for (const word of ['não', 'próximas', 'gravação', 'núcleo', 'decisões', '…', '→']) {
    assert.ok(source.includes(word), `palavra UTF-8 ausente: ${word}`);
  }
});

test('o assistente começa em estado de carregamento explícito', () => {
  const markup = renderToStaticMarkup(
    createElement(BuilderWizard, {
      root: 'C:\\projeto',
      onStatus: () => {},
      onClose: () => {},
    }),
  );

  assert.match(markup, /Architecture Builder/);
  assert.match(markup, /Carregando descoberta e rascunho/);
  assert.match(markup, /C:\\projeto/);
});
