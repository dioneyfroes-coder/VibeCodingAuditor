import assert from 'node:assert/strict';
import test from 'node:test';

import {
  CHECKUP_STATUS_LABELS,
  checkupHighlights,
  checkupStartItems,
  coverageGapLines,
  coverageScopeNotice,
  explanationLines,
  findingTitle,
  groupFindings,
  groupForSeverity,
  historyChangeLines,
  nextActionLine,
  technicalLines,
} from '../out/checkupView.js';

function coverage(partial = false) {
  return {
    code_files_included: 4,
    code_files_analyzed: 3,
    code_files_not_analyzed: 1,
    unsupported_code_extensions: [{ extension: 'rb', files: 1 }],
    partial,
  };
}

function finding(severity, id = `${severity}-1`) {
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
  };
}

function explanation() {
  return {
    plain_title: 'Uma parte depende de outra',
    kind: 'confirmed',
    observed: 'O módulo A usa o módulo B.',
    meaning: 'Isso cria uma ligação que pode dificultar mudanças.',
    why_it_matters: 'A alteração de A pode exigir alteração em B.',
    next_steps: ['Confirmar a intenção', 'Decidir se a ligação faz sentido'],
    review_before_changing: 'Revise o contrato antes de mudar.',
    scope: 'Apenas arquivos incluídos na análise.',
  };
}

test('severidades viram seções sem criar nova classificação', () => {
  assert.equal(groupForSeverity('error'), 'found');
  assert.equal(groupForSeverity('warning'), 'attention');
  assert.equal(groupForSeverity('needs_review'), 'review');
  assert.equal(groupForSeverity('info'), 'info');

  const grouped = groupFindings([
    finding('needs_review'),
    finding('error'),
    finding('warning', 'warning-2'),
  ]);
  assert.deepEqual(grouped.found.map((item) => item.id), ['error-1']);
  assert.deepEqual(grouped.attention.map((item) => item.id), ['warning-2']);
  assert.deepEqual(grouped.review.map((item) => item.id), ['needs_review-1']);
});

test('aviso de cobertura aparece somente quando a análise foi parcial', () => {
  const notice =
    'Cobertura parcial: nem todo o código foi analisado. "Nenhum problema encontrado" vale somente para os arquivos analisados.';
  assert.equal(coverageScopeNotice({ ...coverage(), partial: false, code_files_not_analyzed: 0 }), null);
  assert.equal(coverageScopeNotice({ ...coverage(), partial: true }), notice);
  assert.equal(
    coverageScopeNotice({ ...coverage(), partial: false, code_files_not_analyzed: 1 }),
    notice,
  );
});

test('resumo mostra contagens do núcleo e lacunas recebidas', () => {
  const highlights = checkupHighlights(
    { findings: 3, errors: 1, warnings: 1, infos: 0, needs_review: 1 },
    coverage(true),
    ['algumas pastas ficaram de fora'],
  );
  assert.deepEqual(highlights, [
    { label: 'Verificado', value: '3 de 4 arquivos' },
    { label: 'Problemas comprovados', value: '1' },
    { label: 'Pontos de atenção', value: '1' },
    { label: 'Em revisão humana', value: '1' },
    { label: 'Não analisado', value: '1 arquivo; 1 limitação' },
  ]);
});

test('primeiros itens seguem a classificação e a ordem original, sem nota', () => {
  const items = [
    finding('info', 'i'),
    finding('needs_review', 'r'),
    finding('error', 'e2'),
    finding('error', 'e1'),
  ];
  assert.deepEqual(checkupStartItems(items).map((item) => item.id), ['e2', 'e1', 'r']);
  assert.deepEqual(checkupStartItems(items, 1).map((item) => item.id), ['e2']);
  assert.deepEqual(items.map((item) => item.id), ['i', 'r', 'e2', 'e1']);
});

test('explicação vem antes dos detalhes técnicos e funciona sem campo novo', () => {
  const item = finding('error');
  assert.equal(findingTitle(item), item.title);
  assert.deepEqual(explanationLines(undefined, item.message), [
    { label: 'O que foi visto', text: item.message },
  ]);

  const withExplanation = { ...item, explanation: explanation() };
  assert.equal(findingTitle(withExplanation), 'Uma parte depende de outra');
  const lines = explanationLines(withExplanation.explanation, item.message);
  assert.deepEqual(lines.map((line) => line.label), [
    'O que foi visto',
    'O que isso significa',
    'Por que importa',
    'Próximos passos',
    'Revise antes de mudar',
    'Escopo',
  ]);
  assert.match(lines[3].text, /Confirmar a intenção/);

  const technical = technicalLines(item);
  assert.deepEqual(technical.map((line) => line.label), [
    'Onde',
    'Regra',
    'Evidência',
    'O que era esperado',
    'Sugestão do núcleo',
    'Referência',
  ]);
  assert.equal(technical[0].text, 'src/error-1.rs, linha 7');
  assert.equal(technical[1].text, 'Dependência não permitida');
});

test('lacunas de cobertura e próxima ação não inventam conclusões', () => {
  assert.deepEqual(coverageGapLines(coverage(), ['sem analisador para go']), [
    '1 arquivo não analisado.',
    '.rb: 1 arquivo sem analisador.',
    'sem analisador para go',
  ]);
  assert.match(nextActionLine('discovery', false, true), /check-up sem contrato/);
  assert.match(nextActionLine('checkup', true, false), /decida se o ciclo precisa mudar/);
  assert.match(nextActionLine('checkup', false, false), /Nenhum ciclo foi encontrado/);
  assert.match(nextActionLine('compliance', true, false), /Abra um item/);
  assert.match(nextActionLine('compliance', false, false), /Não há achados/);
  assert.match(nextActionLine('compliance', true, true), /não pôde ser analisado/);
});

test('status do check-up traduz as três situações sem inventar conclusão', () => {
  assert.deepEqual(CHECKUP_STATUS_LABELS, {
    no_findings: 'não encontrou',
    needs_review: 'precisa de revisão',
    not_verified: 'não conseguiu verificar',
  });
});

test('comparação histórica usa apenas contagens já registradas', () => {
  const previous = { findings: 4, errors: 2, warnings: 1, infos: 1, needs_review: 1 };
  const current = { findings: 3, errors: 1, warnings: 1, infos: 1, needs_review: 1 };
  assert.deepEqual(historyChangeLines(previous, current), [
    'Achados: 4 → 3 (-1)',
    'Problemas comprovados: 2 → 1 (-1)',
  ]);
  assert.deepEqual(historyChangeLines(current, current), ['Sem mudança nas contagens.']);
});
