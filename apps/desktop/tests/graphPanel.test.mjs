import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import test from 'node:test';

import { GraphPanel } from '../out/DetailPanels.js';

function edge(from, to, kind, line) {
  return {
    from,
    to,
    kind,
    path: 'src/exemplo.ts',
    line,
    evidence: 'import exemplo',
    detail: 'relação observada',
  };
}

function analysis() {
  const edges = [
    edge('apps/desktop/src/main.tsx', './styles.css', 'unresolved', 7),
    edge('cli', 'core', 'allowed', 10),
    edge('cli', 'core', 'allowed', 20),
    edge('desktop-backend', 'core', 'allowed', 11),
    edge('core', 'explanations', 'unresolved', 12),
  ];
  return {
    modules: ['core', 'cli', 'desktop-backend', 'desktop-frontend', 'vscode-extension'],
    edges,
    limitations: [],
    coverage: {
      code_files_included: 5,
      code_files_analyzed: 5,
      code_files_not_analyzed: 0,
      unsupported_code_extensions: [],
      partial: false,
    },
  };
}

test('o mapa inclui a origem de arquivo e deduplica linhas repetidas', () => {
  const markup = renderToStaticMarkup(createElement(GraphPanel, { analysis: analysis() }));

  assert.match(markup, /<title>apps\/desktop\/src\/main\.tsx<\/title>/);
  assert.match(markup, /<title>\.\/styles\.css<\/title>/);
  assert.equal((markup.match(/<line\b/g) ?? []).length, 4);
  assert.match(markup, /Ver as 5 ligações \(4 no mapa\)/);
});

test('o mapa nomeia os módulos sem ligação observada', () => {
  const markup = renderToStaticMarkup(createElement(GraphPanel, { analysis: analysis() }));

  assert.match(markup, /id="grafo-sem-ligacao"/);
  assert.match(markup, /Sem ligação observada: desktop-frontend, vscode-extension/);
  assert.doesNotMatch(markup, /Sem ligação observada: [^<]*styles\.css/);
  assert.match(markup, /Ligações entre processos ficam na descoberta/);
});
