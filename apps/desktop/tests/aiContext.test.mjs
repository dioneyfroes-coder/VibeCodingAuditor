import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import test from 'node:test';

import AiContextPanel from '../out/AiContextPanel.js';
import CheckupPanel from '../out/CheckupPanel.js';
import {
  CONTEXT_PRIVACY_NOTICE,
  contextFeedback,
  contextTargetLabel,
} from '../out/aiContextView.js';

const finding = {
  id: 'checkup.cycle:src/a.rs',
  rule_id: 'checkup.cycle',
  severity: 'needs_review',
  title: 'Ciclo detectado',
  message: 'Há um ciclo entre arquivos.',
  path: 'src/a.rs',
  line_start: 3,
  line_end: null,
  evidence: 'use crate::b::B;',
  expected: 'nenhum ciclo',
  suggestion: 'Revise a ligação.',
  confidence: null,
  explanation: null,
};

function report() {
  return {
    project: 'demonstracao',
    schema_version: 0,
    report_schema_version: 3,
    summary: {
      files_included: 2,
      files_skipped: 0,
      modules: 2,
      packages: 0,
      edges: 1,
      findings: 1,
      errors: 0,
      warnings: 0,
      infos: 0,
      needs_review: 1,
    },
    skip_summary: { total: 0, reasons: [] },
    findings: [finding],
    limitations: [],
    coverage: {
      code_files_included: 2,
      code_files_analyzed: 2,
      code_files_not_analyzed: 0,
      unsupported_code_extensions: [],
      partial: false,
    },
    mode: 'checkup',
    contract: { status: 'missing' },
  };
}

function checkupMarkup() {
  return renderToStaticMarkup(
    createElement(CheckupPanel, {
      report: report(),
      severityFilter: 'all',
      ruleFilter: 'all',
      showAllFindings: false,
      onSeverityFilter: () => {},
      onRuleFilter: () => {},
      onShowAll: () => {},
      onShowLess: () => {},
      onCopyContext: () => {},
    }),
  );
}

test('o destino do texto distingue resumo de achado', () => {
  assert.equal(contextTargetLabel(null), 'resumo do relatório');
  assert.equal(
    contextTargetLabel('checkup.cycle:src/a.rs'),
    'achado checkup.cycle:src/a.rs',
  );
});

test('o feedback sempre diz se houve envio', () => {
  assert.match(contextFeedback(false, false), /Nenhum envio foi feito/);
  assert.match(contextFeedback(true, false), /decisão continua sua/);
  assert.match(contextFeedback(false, true), /Preparando o texto localmente/);
});

test('o painel mostra aviso, texto editável e ação explícita', () => {
  const markup = renderToStaticMarkup(
    createElement(AiContextPanel, {
      text: '# Contexto para IA',
      target: 'achado checkup.cycle:src/a.rs',
      copied: false,
      busy: false,
      onTextChange: () => {},
      onCopy: () => {},
      onClose: () => {},
    }),
  );

  assert.ok(markup.includes(CONTEXT_PRIVACY_NOTICE));
  assert.match(markup, /<textarea/);
  assert.match(markup, /# Contexto para IA/);
  assert.match(markup, /Você pode editar o texto antes de copiar/);
  assert.match(markup, /Copiar texto revisado/);
  assert.match(markup, /Fechar/);
  assert.ok(
    markup.indexOf(CONTEXT_PRIVACY_NOTICE) < markup.indexOf('<textarea'),
    'aviso deve vir antes da edição',
  );
});

test('confirmação de cópia aparece no estado acessível', () => {
  const markup = renderToStaticMarkup(
    createElement(AiContextPanel, {
      text: 'texto revisado',
      target: 'resumo do relatório',
      copied: true,
      busy: false,
      onTextChange: () => {},
      onCopy: () => {},
      onClose: () => {},
    }),
  );
  assert.match(markup, /Contexto copiado\. Confira o destino/);
  assert.match(markup, /aria-live="polite"/);
});

test('o painel de resultados oferece contexto do resumo e de cada achado', () => {
  const markup = checkupMarkup();
  assert.match(markup, /Copiar contexto do resumo/);
  assert.match(markup, /Copiar contexto deste achado/);
});
