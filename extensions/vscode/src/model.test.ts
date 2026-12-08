import assert from 'node:assert/strict';
import test from 'node:test';

import {
  AuditReport,
  CheckupRun,
  ComplianceRun,
  DiagnosticSeverityName,
  DiscoveryRun,
  Finding,
  FindingExplanation,
  Severity,
  buildDiagnostics,
  checkupMessages,
  coverageNotice,
  diagnosticMessage,
  diagnosticRange,
  discoveryMessages,
  discoveryStructureLines,
  exceptionMessages,
  findingDetailMarkdown,
  findingPickLabel,
  hasViolationDiagnostics,
  modeLabel,
  parseCliRun,
  runSummaryMessage,
  severityToDiagnosticSeverity,
} from './model';

/// Achado mínimo com valores explícitos para os testes de conversão.
function finding(overrides: Partial<Finding> = {}): Finding {
  return {
    id: 'dep.not_allowed:domain:src/domain/lib.rs:2',
    rule_id: 'dep.not_allowed',
    severity: 'error' as Severity,
    title: 'Dependência não permitida',
    message: 'O módulo domain usa infrastructure.',
    path: 'src/domain/lib.rs',
    line_start: 2,
    line_end: 4,
    evidence: 'use infrastructure::Client;',
    expected: 'A dependência deve constar em allowed_dependencies.',
    suggestion: 'Ajuste o contrato ou a importação.',
    confidence: null,
    ...overrides,
  };
}

/// Relatório com um achado, usado para verificar a conversão completa.
function reportWith(severity: Severity): AuditReport {
  return {
    project: 'projeto-teste',
    schema_version: 1,
    summary: {
      files_included: 1,
      files_skipped: 0,
      modules: 1,
      packages: 0,
      edges: 1,
      findings: 1,
      errors: 1,
      warnings: 0,
      infos: 0,
      needs_review: 0,
    },
    findings: [finding({ severity })],
    limitations: [],
  };
}

test('severidades do núcleo são mapeadas sem inventar precisão', () => {
  const expected: Record<Severity, DiagnosticSeverityName> = {
    error: 'error',
    warning: 'warning',
    info: 'information',
    needs_review: 'warning',
  };
  for (const severity of Object.keys(expected) as Severity[]) {
    assert.equal(severityToDiagnosticSeverity(severity), expected[severity]);
  }
});

test('linhas 1-based viram intervalos 0-based', () => {
  assert.deepEqual(diagnosticRange(finding()), {
    startLine: 1,
    startCharacter: 0,
    endLine: 3,
    endCharacter: Number.MAX_SAFE_INTEGER,
  });
  assert.deepEqual(diagnosticRange(finding({ line_start: null, line_end: null })), {
    startLine: 0,
    startCharacter: 0,
    endLine: 0,
    endCharacter: Number.MAX_SAFE_INTEGER,
  });
});

test('mensagem do Problems é curta, legível e rastreável', () => {
  const message = diagnosticMessage(finding());
  assert.match(message, /^\[dep\.not_allowed:domain:src\/domain\/lib\.rs:2\]/);
  assert.match(message, /Dependência não permitida/);
  assert.match(message, /O módulo domain usa infrastructure/);
  assert.ok(!message.includes('Evidência:'));
  assert.ok(!message.includes('Esperado:'));
  assert.ok(!message.includes('Sugestão:'));
  assert.ok(message.length < 300);
});

test('mensagem curta prefere o título e o significado explicados pelo núcleo', () => {
  const explanation: FindingExplanation = {
    plain_title: 'Uma dependência atravessa uma camada',
    kind: 'confirmed',
    observed: 'O arquivo A usa B.',
    meaning: 'A mudança em A pode afetar B.',
    why_it_matters: 'A camada espera não conhecer B.',
    next_steps: ['Revise a importação.'],
    review_before_changing: 'Confirme o contrato.',
    scope: 'Importações estáticas.',
  };
  const message = diagnosticMessage(finding({ explanation }));

  assert.match(message, /Uma dependência atravessa uma camada/);
  assert.match(message, /A mudança em A pode afetar B\./);
  assert.ok(!message.includes('use infrastructure::Client;'));
  assert.match(findingPickLabel(finding({ explanation })), /^\[erro\] Uma dependência/);
});

test('diagnósticos preservam arquivo, regra e severidade do relatório', () => {
  const report = reportWith('needs_review');
  const descriptors = buildDiagnostics(report);

  assert.equal(descriptors.length, 1);
  assert.equal(descriptors[0].path, 'src/domain/lib.rs');
  assert.equal(descriptors[0].code, 'dep.not_allowed');
  assert.equal(descriptors[0].severity, 'warning');
  assert.equal(descriptors[0].range.startLine, 1);
});

/// Execução de conformidade com o modo explícito produzido pela CLI.
function complianceRun(): ComplianceRun {
  return {
    ...reportWith('error'),
    mode: 'compliance',
    contract: { status: 'present', schema_version: 1 },
  };
}

/// Execução de descoberta com dados brutos produzidos pelo núcleo.
function discoveryRun(): DiscoveryRun {
  return {
    mode: 'discovery',
    contract: { status: 'missing' },
    candidates: {
      candidate_modules: [],
      observed_dependencies: [
        {
          source: 'src/lib.rs',
          target: 'domain',
          resolution: 'resolved',
          detail: 'módulo local',
          line: 2,
          evidence: 'use domain::x;',
        },
        {
          source: 'src/main.rs',
          target: 'serde',
          resolution: 'external',
          detail: 'crate externo',
          line: null,
          evidence: null,
        },
      ],
      ambiguities: [],
      languages: [],
      component_topology: {
        components: [
          {
            id: 'manifest:package.json',
            name: 'demo-web',
            origin: 'declared_package',
            paths: ['apps/web'],
            roles: ['frontend'],
            role_confidence: 'média',
            evidence: ['package.json: react'],
            limitations: [],
          },
        ],
        limitations: [],
      },
      integrations: [
        {
          component: 'demo-web',
          kind: 'http_call',
          source: 'apps/web/src/api.ts',
          target: 'GET /api/users',
          line: 3,
          evidence: "fetch('/api/users')",
          state: 'matched',
          detail: 'rota local correspondente',
        },
      ],
      limitations: ['sem analisador para .rb'],
    },
  };
}

/// Execução de check-up com uma verificação classificada pelo núcleo.
function checkupRun(): CheckupRun {
  return {
    ...reportWith('needs_review'),
    summary: {
      files_included: 2,
      files_skipped: 1,
      modules: 0,
      packages: 0,
      edges: 2,
      findings: 1,
      errors: 0,
      warnings: 0,
      infos: 0,
      needs_review: 1,
    },
    findings: [
      finding({
        id: 'checkup.cycle:src/a.ts->src/b.ts',
        rule_id: 'checkup.cycle',
        title: 'Ciclo entre arquivos observados: src/a.ts, src/b.ts',
      }),
    ],
    mode: 'checkup',
    contract: { status: 'missing' },
    checkup: {
      observations: [
        'Pontos para revisão: 1 dependência(s) declarada(s) em manifesto ligam componentes com papéis prováveis diferentes. Isso é acoplamento observado, não violação; confirme se a fronteira é pretendida.'
      ],
      checks: [
        {
          id: 'checkup.cycle',
          label: 'Ciclos entre arquivos observados',
          status: 'needs_review',
          detail: '1 ciclo encontrado nas relações analisadas.',
          finding_count: 1,
        },
      ],
      limitations: ['somente importações estáticas resolvidas'],
    },
  };
}

test('JSON da CLI distingue conformidade, descoberta e check-up sem reavaliar regras', () => {
  const compliance = parseCliRun(complianceRun());
  assert.equal(compliance.mode, 'compliance');
  assert.equal(hasViolationDiagnostics(compliance), true);
  assert.equal(buildDiagnostics(compliance).length, 1);

  const discovery = parseCliRun(discoveryRun());
  assert.equal(discovery.mode, 'discovery');
  assert.equal(hasViolationDiagnostics(discovery), false);

  const checkup = parseCliRun(checkupRun());
  assert.equal(checkup.mode, 'checkup');
  assert.equal(hasViolationDiagnostics(checkup), false);
});

test('JSON legado sem modo continua sendo tratado como conformidade', () => {
  const legacy = parseCliRun(reportWith('warning'));
  assert.equal(legacy.mode, 'compliance');
  assert.deepEqual(legacy.contract, { status: 'present', schema_version: 1 });
});

test('modo desconhecido e descoberta malformada são recusados explicitamente', () => {
  assert.throws(() => parseCliRun({ mode: 'outro' }), /Modo desconhecido/);
  assert.throws(
    () => parseCliRun({ mode: 'discovery', contract: { status: 'missing' } }),
    /candidatos/,
  );
  assert.throws(
    () => parseCliRun({ mode: 'checkup', findings: [], summary: {} }),
    /check-up/,
  );
});

test('check-up mostra verificações e limitações como informação, nunca como violação', () => {
  const run = parseCliRun(checkupRun());
  if (run.mode !== 'checkup') {
    assert.fail('a CLI devolveu um modo diferente de check-up');
  }
  const messages = checkupMessages(run);
  assert.ok(messages.some((message) => message.includes('Check-up rápido')));
  assert.ok(
    messages.some((message) => message.includes('Identificado: Pontos para revisão')),
  );
  assert.ok(
    messages.some(
      (message) => message.includes('Ciclos entre arquivos observados') && message.includes('needs_review'),
    ),
  );
  assert.ok(messages.some((message) => message.includes('somente importações estáticas')));
  assert.ok(!messages.some((message) => message.includes('dep.not_allowed')));
});

test('descoberta mostra observações e orientação, nunca diagnósticos de violação', () => {
  const messages = discoveryMessages(discoveryRun());
  assert.ok(messages.some((message) => message.includes('sem auditor.toml')));
  assert.ok(messages.some((message) => message.includes('src/lib.rs → domain')));
  assert.ok(messages.some((message) => message.includes('externa')));
  assert.ok(messages.some((message) => message.includes('sem analisador para .rb')));
  assert.ok(messages.some((message) => message.includes('Architecture Builder')));
  assert.ok(!messages.some((message) => message.includes('dep.not_allowed')));
});

test('descoberta mostra partes e relações vindas da CLI sem virar diagnóstico', () => {
  const run = parseCliRun(discoveryRun());
  if (run.mode !== 'discovery') {
    assert.fail('a CLI devolveu um modo diferente de descoberta');
  }
  const lines = discoveryStructureLines(run);
  assert.equal(lines.length, 2);
  assert.match(lines[0], /Parte demo-web \(apps\/web\): interface \(frontend\); confiança média/);
  assert.match(lines[1], /Relação GET \/api\/users: confirmada localmente/);

  const messages = discoveryMessages(run);
  assert.ok(messages.some((message) => message.includes('Parte demo-web')));
  assert.equal(hasViolationDiagnostics(run), false);
});

test('resumo e rótulo do modo vêm dos dados da CLI', () => {
  assert.match(runSummaryMessage(complianceRun()), /1 achado/);
  assert.match(runSummaryMessage(discoveryRun()), /2 relações observadas/);
  assert.match(runSummaryMessage(checkupRun()), /1 item a revisar · sem usar contrato/);
  assert.equal(modeLabel(complianceRun()), 'conformidade (contrato v1)');
  assert.equal(modeLabel(discoveryRun()), 'descoberta (sem contrato)');
  assert.equal(modeLabel(checkupRun()), 'check-up rápido (sem usar contrato)');
});

test('aviso de cobertura usa o mesmo texto da CLI e não aparece quando completa', () => {
  assert.equal(coverageNotice(undefined), null);
  assert.equal(
    coverageNotice({ code_files_included: 4, code_files_analyzed: 4, partial: false }),
    null,
  );
  assert.match(
    coverageNotice({
      code_files_included: 4,
      code_files_analyzed: 2,
      code_files_not_analyzed: 2,
      partial: true,
    }) ?? '',
    /Cobertura parcial: nem todo o código foi analisado/,
  );
  assert.match(
    coverageNotice({ code_files_included: 4, code_files_analyzed: 3, code_files_not_analyzed: 1 }) ??
      '',
    / vale somente para os arquivos analisados\./,
  );
});

test('exceções aplicadas aparecem no resumo e nas mensagens sem ocultar achados', () => {
  const report: AuditReport = {
    ...reportWith('error'),
    exceptions_applied: [
      {
        rule: 'guarda',
        rule_id: 'dep.custom_not_allowed',
        from: 'domain',
        to: 'application',
        path: 'src/domain/lib.rs',
        justification: 'Integração temporária revisada',
        expires_on: '2026-12-31',
        finding_id: 'dep.custom_not_allowed:guarda:1',
        finding_path: 'src/domain/lib.rs',
        finding_line: 7,
      },
    ],
  };
  const run = parseCliRun({
    ...report,
    mode: 'compliance',
    contract: { status: 'present', schema_version: 3 },
  });
  assert.equal(hasViolationDiagnostics(run), true);
  if (!hasViolationDiagnostics(run)) {
    return;
  }

  assert.match(runSummaryMessage(run), /1 achado/);
  assert.match(runSummaryMessage(run), /1 exceção aplicada/);
  assert.equal(buildDiagnostics(run).length, 1);
  const lines = exceptionMessages(run);
  assert.equal(lines.length, 1);
  assert.match(lines[0], /exceção aplicada: guarda domain → application/);
  assert.match(lines[0], /Integração temporária revisada/);
  assert.match(lines[0], /dep\.custom_not_allowed: src\/domain\/lib\.rs/);
  assert.deepEqual(exceptionMessages(reportWith('error')), []);
});

test('novas regras de domínio e personalizada são convertidas sem lógica específica', () => {
  for (const ruleId of ['dep.domain_not_allowed', 'dep.custom_not_allowed']) {
    const report = {
      ...reportWith('needs_review'),
      findings: [
        finding({
          id: `${ruleId}:domain:application:src/domain/lib.rs`,
          rule_id: ruleId,
          title: 'Dependência não permitida pela regra declarada',
          severity: 'needs_review' as Severity,
        }),
      ],
    };
    const [descriptor] = buildDiagnostics(report);
    assert.equal(descriptor.code, ruleId);
    assert.equal(descriptor.severity, 'warning');
    assert.match(descriptor.message, new RegExp(`^\\[${ruleId.replaceAll('.', '\\.')}:`));
  }
});

test('nova regra de camada é convertida sem lógica específica na extensão', () => {
  const layerFinding = finding({
    id: 'dep.layer_not_allowed:web:infrastructure:src/web/lib.rs',
    rule_id: 'dep.layer_not_allowed',
    title: 'Dependência entre camadas não permitida: presentation -> infrastructure',
    message: 'A camada presentation usa infrastructure.',
    path: 'src/web/lib.rs',
    line_start: 3,
    line_end: 3,
    evidence: 'use infrastructure::Database;',
    expected: 'application',
    suggestion: 'Revise o uso de infrastructure.',
  });
  const report = { ...reportWith('error'), findings: [layerFinding] };
  const [descriptor] = buildDiagnostics(report);

  assert.equal(descriptor.code, 'dep.layer_not_allowed');
  assert.equal(descriptor.severity, 'error');
  assert.equal(descriptor.range.startLine, 2);
  assert.match(descriptor.message, /^\[dep\.layer_not_allowed:web:infrastructure:/);
  assert.match(descriptor.message, /A camada presentation usa infrastructure\./);
  assert.ok(!descriptor.message.includes('use infrastructure::Database;'));
});

test('detalhes do achado mostram explicação e evidência sem duplicar limitações', () => {
  const explanation: FindingExplanation = {
    plain_title: 'Alguns arquivos formam um ciclo',
    kind: 'needs_review',
    observed: 'A usa B e B volta a A.',
    meaning: 'A mudança em um afeta o outro.',
    why_it_matters: 'Pode dificultar alterações isoladas.',
    next_steps: ['Confirme se o ciclo é intencional.'],
    review_before_changing: 'Não trate isto como violação.',
    scope: 'Importações estáticas resolvidas.',
  };
  const item = finding({
    id: 'checkup.cycle:src/a.ts->src/b.ts',
    rule_id: 'checkup.cycle',
    severity: 'needs_review' as Severity,
    explanation,
  });
  const run: CheckupRun = {
    ...checkupRun(),
    findings: [item],
    limitations: ['somente importações estáticas'],
    checkup: {
      ...checkupRun().checkup,
      limitations: ['somente importações estáticas'],
    },
    coverage: {
      code_files_included: 4,
      code_files_analyzed: 2,
      code_files_not_analyzed: 2,
      partial: true,
    },
  };

  const detail = findingDetailMarkdown(item, run);

  assert.match(detail, /^# Alguns arquivos formam um ciclo/);
  assert.match(detail, /O que foi visto: A usa B e B volta a A\./);
  assert.match(detail, /Por que importa: Pode dificultar alterações isoladas\./);
  assert.match(detail, /```text/);
  assert.match(detail, /use infrastructure::Client;/);
  assert.match(detail, /Cobertura parcial:/);
  assert.match(detail, /a extensão não reavaliou regras/);
  assert.equal(detail.match(/somente importações estáticas/g)?.length, 1);
});

test('relatório legado sem explicação ou cobertura ainda produz detalhes úteis', () => {
  const run = complianceRun();
  const detail = findingDetailMarkdown(run.findings[0], run);

  assert.match(detail, /O que foi visto: O módulo domain usa infrastructure\./);
  assert.match(detail, /## Evidência/);
  assert.match(detail, /Nenhuma limitação registrada\./);
  assert.ok(!detail.includes('Cobertura parcial:'));
});
