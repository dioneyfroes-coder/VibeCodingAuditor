import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import test from 'node:test';

import { DiscoveryPanel } from '../out/DetailPanels.js';

function report() {
  return {
    candidates: {
      candidate_modules: [],
      observed_dependencies: [
        { source: 'a.ts', target: 'domain', resolution: 'observed', detail: 'use', line: 1, evidence: 'x' },
      ],
      ambiguities: [],
      languages: [],
      component_topology: {
        components: [
          {
            id: 'manifest:frontend/package.json',
            name: '@demo/web',
            origin: 'declared_package',
            paths: ['frontend'],
            files: 2,
            ecosystems: ['npm'],
            roles: ['frontend'],
            role_confidence: 'média',
            evidence: ['package.json: react'],
            limitations: [],
            directory_responsibilities: [
              {
                path: 'src/components',
                candidates: ['apresentação'],
                confidence: 'média',
                confidence_detail: 'nome corroborado por extensão',
                evidence: ['src/components/Button.tsx'],
                limitations: [],
              },
            ],
            ecosystem_signals: [{ name: 'react', kind: 'framework', evidence: ['package.json'], limitations: [] }],
          },
        ],
        limitations: [],
      },
      integrations: [
        {
          component: '@demo/web',
          kind: 'http_call',
          source: 'frontend/src/api.ts',
          target: 'GET /api/users',
          line: 4,
          evidence: "await fetch('/api/users');",
          state: 'matched',
          detail: 'método e caminho correspondem à rota local',
        },
      ],
      limitations: ['analisador parcial'],
    },
    analysis: { limitations: [] },
  };
}

function render(showAll = false) {
  return renderToStaticMarkup(
    createElement(DiscoveryPanel, {
      report: report(),
      showAll,
      onShowAll: () => {},
      onShowLess: () => {},
      onOpenWizard: () => {},
    }),
  );
}

test('painel de descoberta responde pelas perguntas de uma pessoa iniciante', () => {
  const markup = render();
  assert.match(markup, /O que encontramos/);
  assert.match(markup, /Que tipo de projeto parece ser/);
  assert.match(markup, /Parece ser um projeto com interface \(frontend\)/);
  assert.match(markup, /Partes principais encontradas/);
  assert.match(markup, /@demo\/web \(frontend\)/);
  assert.match(markup, /Como as partes parecem se comunicar/);
  assert.match(markup, /confirmada localmente/);
  assert.match(markup, /Confirmado e ainda hipótese/);
  assert.match(markup, /Encontrado com evidência mais forte/);
  assert.match(markup, /Ainda precisa de revisão/);
  assert.match(markup, /Detalhes técnicos/);

  assert.ok(
    markup.indexOf('Que tipo de projeto parece ser') < markup.indexOf('Partes principais encontradas'),
    'resumo deve vir antes das partes',
  );
  assert.ok(
    markup.indexOf('Confirmado e ainda hipótese') < markup.indexOf('Detalhes técnicos'),
    'explicação deve vir antes dos detalhes técnicos',
  );
});

test('evidências e responsabilidades ficam disponíveis sem classificar como regra', () => {
  const markup = render();
  assert.match(markup, /Evidências de @demo\/web/);
  assert.match(markup, /src\/components: apresentação — nome corroborado por extensão/);
  assert.match(markup, /Sinal técnico: react \(framework\)/);
  assert.match(markup, /package\.json: react/);
  assert.doesNotMatch(markup, /dep\.not_allowed/);
  assert.doesNotMatch(markup, /violação/);
});
