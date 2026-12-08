import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import test from 'node:test';

import BuilderChoices from '../out/BuilderChoices.js';
import CheckupPanel from '../out/CheckupPanel.js';

function finding(severity, id) {
  return {
    id,
    rule_id: 'dep.not_allowed',
    severity,
    title: `Título técnico ${id}`,
    message: `Mensagem ${id}`,
    path: `src/${id}.rs`,
    line_start: 7,
    line_end: null,
    evidence: 'evidência bruta',
    expected: 'esperado',
    suggestion: 'sugestão',
    confidence: null,
    explanation: {
      plain_title: 'Uma parte depende de outra',
      kind: severity === 'error' ? 'confirmed' : 'needs_review',
      observed: 'O módulo A usa o módulo B.',
      meaning: 'Isso pode dificultar mudanças.',
      why_it_matters: 'Uma alteração pode exigir outra.',
      next_steps: ['Confirmar a intenção'],
      review_before_changing: 'Revise antes de mudar.',
      scope: 'Arquivos incluídos na análise.',
    },
  };
}

function report() {
  return {
    project: 'demonstracao',
    schema_version: 3,
    report_schema_version: 2,
    summary: {
      files_included: 4,
      files_skipped: 0,
      modules: 2,
      packages: 1,
      edges: 2,
      findings: 2,
      errors: 1,
      warnings: 0,
      infos: 0,
      needs_review: 1,
    },
    skip_summary: { total: 0, reasons: [] },
    findings: [finding('needs_review', 'r'), finding('error', 'e')],
    limitations: [],
    coverage: {
      code_files_included: 4,
      code_files_analyzed: 4,
      code_files_not_analyzed: 0,
      unsupported_code_extensions: [],
      partial: false,
    },
  };
}

test('painel começa pela explicação e deixa números em detalhes', () => {
  const markup = renderToStaticMarkup(
    createElement(CheckupPanel, {
      report: report(),
      severityFilter: 'all',
      ruleFilter: 'all',
      showAllFindings: false,
      onSeverityFilter: () => {},
      onRuleFilter: () => {},
      onShowAll: () => {},
      onShowLess: () => {},
    }),
  );

  assert.match(markup, /Resultado: demonstracao/);
  assert.match(markup, /Por onde começar/);
  assert.match(markup, /Uma parte depende de outra/);
  assert.match(markup, /Encontramos/);
  assert.match(markup, /Não conseguimos verificar/);
  assert.match(markup, /Números e cobertura da análise/);
  assert.ok(
    markup.indexOf('O que isso significa') < markup.indexOf('Detalhes técnicos'),
    'explicação deve vir antes dos detalhes técnicos',
  );
  assert.ok(
    markup.indexOf('Por onde começar') < markup.indexOf('Números e cobertura da análise'),
    'resumo deve vir antes dos números internos',
  );
});

test('cobertura parcial aparece em destaque antes dos detalhes', () => {
  const partial = report();
  partial.coverage = {
    ...partial.coverage,
    code_files_analyzed: 3,
    code_files_not_analyzed: 1,
    partial: true,
  };
  const markup = renderToStaticMarkup(
    createElement(CheckupPanel, {
      report: partial,
      severityFilter: 'all',
      ruleFilter: 'all',
      showAllFindings: false,
      onSeverityFilter: () => {},
      onRuleFilter: () => {},
      onShowAll: () => {},
      onShowLess: () => {},
    }),
  );

  assert.match(markup, /Cobertura parcial: nem todo o código foi analisado\. &quot;Nenhum problema encontrado&quot; vale somente para os arquivos analisados\./);
  assert.ok(
    markup.indexOf('Cobertura parcial:') < markup.indexOf('Por onde começar'),
    'aviso deve virar parte do resumo',
  );
  assert.match(markup, /checkup-aviso-cobertura/);
});

test('cobertura completa não recebe aviso de escopo', () => {
  const markup = renderToStaticMarkup(
    createElement(CheckupPanel, {
      report: report(),
      severityFilter: 'all',
      ruleFilter: 'all',
      showAllFindings: false,
      onSeverityFilter: () => {},
      onRuleFilter: () => {},
      onShowAll: () => {},
      onShowLess: () => {},
    }),
  );

  assert.doesNotMatch(markup, /Cobertura parcial:/);
});

test('primeira pergunta oferece exemplo e opção para quem não sabe', () => {
  const markup = renderToStaticMarkup(
    createElement(BuilderChoices, { selected: 'basico', onSelect: () => {} }),
  );
  assert.match(markup, /O que você quer entender primeiro\?/);
  assert.match(markup, /Não sei; quero começar com algo simples/);
  assert.match(markup, /Exemplo:/);
  assert.match(markup, /name="intencao-arquitetura"/);
});

test('observações do check-up aparecem como informação, inclusive pontos de fronteira', () => {
  const withObservations = report();
  withObservations.checkup = {
    observations: [
      'Pontos para revisão: 1 dependência(s) declarada(s) em manifesto ligam componentes com papéis prováveis diferentes. Isso é acoplamento observado, não violação; confirme se a fronteira é pretendida.',
      'Exemplo: @demo/web declara @demo/api (frontend → backend/api; evidência: packages/web/package.json:dependencies.@demo/api = workspace:*)',
    ],
    checks: [],
    limitations: [],
  };
  const markup = renderToStaticMarkup(
    createElement(CheckupPanel, {
      report: withObservations,
      severityFilter: 'all',
      ruleFilter: 'all',
      showAllFindings: false,
      onSeverityFilter: () => {},
      onRuleFilter: () => {},
      onShowAll: () => {},
      onShowLess: () => {},
    }),
  );

  assert.match(markup, /Verificações do check-up/);
  assert.match(markup, /O que foi identificado/);
  assert.match(markup, /Pontos para revisão/);
  assert.match(markup, /@demo\/web declara @demo\/api/);
});
