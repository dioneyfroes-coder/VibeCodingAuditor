import assert from 'node:assert/strict';
import test from 'node:test';

import {
  AI_TASK_QUESTIONS,
  ASSISTED_PRIVACY_NOTICE,
  analysisSections,
  assistedAnalysisText,
  builderProfileLabel,
  builderSuggestionText,
  claimKind,
  claimKindLabel,
  claimOrigin,
  claimOriginLabel,
  previewEvidenceLines,
  previewSummaryLines,
} from '../out/assistedAnalysis.js';

function samplePreview() {
  return {
    fingerprint: 'abc123',
    destination: 'http://127.0.0.1:11434/v1/chat/completions (modelo-local)',
    processing: 'local',
    request: {
      schema_version: 1,
      task: 'intent_implementation_comparison',
      model: 'modelo-local',
      question: AI_TASK_QUESTIONS.intent_implementation_comparison,
      system_prompt: 'prompt fixo',
      context_used_bytes: 120,
      max_context_bytes: 1024,
      skipped_evidence: 1,
      limitations: ['trechos mascarados'],
      evidence: [
        { id: 'fact:report', kind: 'deterministic_fact', text: 'Resumo determinístico' },
        {
          id: 'doc:README.md#L1-L2',
          kind: 'documentation',
          path: 'README.md',
          lines: 'L1-L2',
          text: 'O projeto declara arquitetura hexagonal.',
        },
      ],
    },
  };
}

test('prévia lista destino, contagens e documentos/fatos antes do envio', () => {
  const lines = previewSummaryLines(samplePreview());
  assert.match(lines.join('\n'), /Destino: http:\/\/127\.0\.0\.1/);
  assert.match(lines.join('\n'), /local \(sem serviço externo\)/);
  assert.match(lines.join('\n'), /1 trecho de documentação e 1 fato determinístico/);
  assert.match(lines.join('\n'), /Trechos deixados de fora pelo limite: 1/);
  assert.match(lines.join('\n'), /Impressão digital do conteúdo: abc123/);

  const evidence = previewEvidenceLines(samplePreview().request);
  assert.match(evidence[0], /Fato determinístico — resumo determinístico/);
  assert.match(evidence[1], /Documentação — README\.md \(L1-L2\)/);
});

test('afirmação distingue fato, hipótese e não determinado', () => {
  assert.equal(claimKind({ text: 'há evidência', evidence_ids: ['doc:1'], hypothesis: false }), 'fact');
  assert.equal(claimKind({ text: 'pode ser', evidence_ids: ['doc:1'], hypothesis: true }), 'hypothesis');
  assert.equal(claimKind({ text: 'Não foi possível determinar', evidence_ids: [], hypothesis: false }), 'unknown');
  assert.equal(claimKindLabel('fact'), 'Afirmação com fonte');
  assert.equal(claimKindLabel('hypothesis'), 'Hipótese');
  assert.equal(claimKindLabel('unknown'), 'Não determinado');
});

test('origem da afirmação distingue declaração, fato observado e mistura', () => {
  const sources = [
    { evidence_id: 'doc:1', kind: 'documentation', path: 'README.md', quote: 'declara' },
    { evidence_id: 'fact:1', kind: 'deterministic_fact', quote: 'observa' },
  ];
  assert.equal(
    claimOrigin({ text: 'Declara', evidence_ids: ['doc:1'], hypothesis: false }, sources),
    'declared',
  );
  assert.equal(
    claimOrigin({ text: 'Observa', evidence_ids: ['fact:1'], hypothesis: false }, sources),
    'observed',
  );
  assert.equal(
    claimOrigin({ text: 'Ambos', evidence_ids: ['doc:1', 'fact:1'], hypothesis: false }, sources),
    'mixed',
  );
  assert.equal(
    claimOrigin({ text: 'Talvez', evidence_ids: ['doc:1'], hypothesis: true }, sources),
    'hypothesis',
  );
  assert.equal(
    claimOrigin({ text: 'Não foi possível determinar', evidence_ids: [], hypothesis: false }, sources),
    'unknown',
  );
  assert.equal(claimOriginLabel('declared'), 'Declaração documental');
  assert.equal(claimOriginLabel('observed'), 'Fato observado');
  assert.equal(claimOriginLabel('mixed'), 'Declaração documental e fato observado');
});

test('texto copiável inclui provedor, modelo, fontes e limitações', () => {
  const text = assistedAnalysisText({
    provider: 'local_chat_loopback',
    model: 'modelo-local',
    executed_at_epoch_seconds: 0,
    analysis: {
      schema_version: 1,
      task: 'intent_implementation_comparison',
      project_summary: [{ text: 'Não foi possível determinar', evidence_ids: [], hypothesis: false }],
      declared_architecture: [],
      observed_structure: [],
      compatibilities: [],
      divergences: [{ text: 'Diverge', evidence_ids: ['doc:README.md#L1-L2'], hypothesis: false }],
      hypotheses: [],
      risks: [],
      next_steps: ['Revisar manualmente'],
      open_questions: ['Qual é a intenção?'],
      sources: [{ evidence_id: 'doc:README.md#L1-L2', path: 'README.md', lines: 'L1-L2', kind: 'documentation', quote: 'arquitetura hexagonal' }],
      limitations: ['Resposta assistida.'],
      confidence: 'medium',
    },
  });
  assert.match(text, /Provedor: local_chat_loopback/);
  assert.match(text, /Modelo: modelo-local/);
  assert.match(text, /Fontes/);
  assert.match(text, /doc:README\.md#L1-L2/);
  assert.match(text, /Limitações/);
  assert.match(text, /Resposta assistida\./);
});

test('sugestão ao Builder só nomeia perfis existentes e mantém limitações', () => {
  assert.match(builderProfileLabel('clean_hexagonal'), /clean_hexagonal/);
  assert.equal(builderProfileLabel(null), 'Não foi possível determinar um perfil');
  const text = builderSuggestionText({
    provider: 'local_chat_loopback',
    model: 'modelo-local',
    executed_at_epoch_seconds: 0,
    suggestion: {
      schema_version: 1,
      task: 'builder_profile_suggestion',
      profile: 'layered_monolith',
      rationale: [{ text: 'Há camadas citadas.', evidence_ids: ['fact:report'], hypothesis: false }],
      limitations: ['Revisar manualmente.'],
    },
  });
  assert.match(text, /Sugestão assistida de perfil/);
  assert.match(text, /layered_monolith/);
  assert.match(text, /Revisar manualmente\./);
});

test('aviso de privacidade deixa explícito o consentimento e loopback', () => {
  assert.match(ASSISTED_PRIVACY_NOTICE, /Nada é enviado sem revisar/);
  assert.match(ASSISTED_PRIVACY_NOTICE, /loopback/);
  assert.match(ASSISTED_PRIVACY_NOTICE, /nenhum modelo é iniciado automaticamente/i);
});

test('seções da análise preservam a ordem do schema', () => {
  const sections = analysisSections({
    schema_version: 1,
    task: 'document_summary',
    project_summary: [],
    declared_architecture: [],
    observed_structure: [],
    compatibilities: [],
    divergences: [],
    hypotheses: [],
    risks: [],
    next_steps: [],
    open_questions: [],
    sources: [],
    limitations: ['x'],
    confidence: 'low',
  });
  assert.deepEqual(sections.map((s) => s.title), [
    'O que o projeto faz',
    'Arquitetura declarada',
    'Estrutura observada',
    'Compatibilidades',
    'Divergências',
    'Hipóteses',
    'Riscos e impactos',
  ]);
});
