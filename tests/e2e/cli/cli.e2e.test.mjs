import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  cpSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

import { workspaceVersion } from '../../../scripts/check-version.mjs';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const expectedVersion = workspaceVersion(readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8'));
const releaseCli = path.join(repoRoot, 'target', 'release', 'vibe-coding-auditor-cli.exe');
const debugCli = path.join(repoRoot, 'target', 'debug', 'vibe-coding-auditor-cli.exe');
const cli = existsSync(releaseCli) ? releaseCli : debugCli;
const cmdShortcut = path.join(repoRoot, 'vibe-coding-auditor-cli.cmd');

function runCli(args) {
  if (!existsSync(cli)) {
    throw new Error('CLI não encontrada. Execute cargo build --release -p auditor-cli antes do E2E.');
  }
  const result = spawnSync(cli, args, { cwd: repoRoot, encoding: 'utf8', timeout: 60_000 });
  return {
    code: result.status ?? -1,
    stdout: result.stdout ?? '',
    stderr: result.stderr ?? '',
  };
}

function fixture(name) {
  return path.join(repoRoot, 'tests', 'fixtures', 'projects', name);
}

function tempDir(label) {
  return mkdtempSync(path.join(tmpdir(), `vca-e2e-${label}-`));
}

/// Nomes relativos dos arquivos de uma raiz, para provar que a leitura é só leitura.
function fileList(root, directory = root) {
  return readdirSync(directory, { withFileTypes: true })
    .flatMap((entry) => {
      const full = path.join(directory, entry.name);
      return entry.isDirectory() ? fileList(root, full) : [path.relative(root, full)];
    })
    .sort();
}

test('CLI E2E — ajuda e versão usam o executável real', () => {
  const help = runCli(['--help']);
  assert.equal(help.code, 0, help.stderr);
  assert.match(help.stdout, /Auditor local de arquitetura/);
  assert.match(help.stdout, /Usage:/);

  const version = runCli(['--version']);
  assert.equal(version.code, 0, version.stderr);
  assert.equal(version.stdout.trim(), `vibe-coding-auditor-cli ${expectedVersion}`);
});

test('CLI E2E — execução sem argumentos mostra apresentação e ajuda', () => {
  const run = runCli([]);
  assert.equal(run.code, 0, run.stderr);
  assert.match(run.stdout, /Vibe Coding Auditor/);
  assert.match(run.stdout, /Usage:/);
  assert.equal(run.stderr, '');
});

test('CLI E2E — atalho .cmd repassa argumentos sem pausar', () => {
  const result = spawnSync('cmd', ['/c', cmdShortcut, '--version'], {
    cwd: repoRoot,
    encoding: 'utf8',
    timeout: 60_000,
  });
  assert.equal(result.status, 0, result.stderr ?? '');
  assert.equal((result.stdout ?? '').trim(), `vibe-coding-auditor-cli ${expectedVersion}`);
  assert.doesNotMatch(result.stdout ?? '', /Pressione qualquer tecla/);
});

test('CLI E2E — init cria contrato sem sobrescrever existente', () => {
  const root = tempDir('init');
  try {
    const first = runCli(['init', root]);
    assert.equal(first.code, 0, first.stderr);
    const contractPath = path.join(root, 'auditor.toml');
    assert.ok(existsSync(contractPath));
    const original = readFileSync(contractPath, 'utf8');
    assert.match(original, /schema_version = 3/);
    assert.match(original, /\[\[architecture\.domains\]\]/);
    assert.match(original, /\[\[architecture\.rules\]\]/);
    assert.match(original, /\[\[architecture\.exceptions\]\]/);

    const second = runCli(['init', root]);
    assert.equal(second.code, 2);
    assert.match(second.stderr, /Falha operacional|já existe/i);
    assert.equal(readFileSync(contractPath, 'utf8'), original);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('CLI E2E — descoberta sem contrato gera JSON estável', () => {
  const run = runCli(['audit', fixture('discovery_no_contract'), '--format', 'json']);
  assert.equal(run.code, 0, run.stderr);
  const report = JSON.parse(run.stdout);
  assert.equal(report.mode, 'discovery');
  assert.equal(report.contract.status, 'missing');
  assert.equal(report.report_schema_version, 2);
  assert.ok(Array.isArray(report.candidates.candidate_modules));
  assert.ok(Array.isArray(report.candidates.observed_dependencies));
  assert.ok(Array.isArray(report.candidates.component_topology.components));
  assert.ok(Array.isArray(report.candidates.integrations));
});

test('CLI E2E — discover mantém modo descoberta com contrato presente', () => {
  const run = runCli(['discover', fixture('dependencies'), '--format', 'json']);
  assert.equal(run.code, 0, run.stderr);
  const report = JSON.parse(run.stdout);
  assert.equal(report.mode, 'discovery');
  assert.equal(report.contract.status, 'present');
  assert.equal(report.report_schema_version, 2);
  assert.ok(Array.isArray(report.candidates.components));
  assert.ok(Array.isArray(report.candidates.component_topology.components));
  assert.ok(Array.isArray(report.candidates.integrations));
});

test('CLI E2E — auditoria com contrato preserva modo e achados', () => {
  const run = runCli(['audit', fixture('dependencies'), '--format', 'json']);
  assert.equal(run.code, 1);
  const report = JSON.parse(run.stdout);
  assert.equal(report.mode, 'compliance');
  assert.equal(report.contract.status, 'present');
  assert.ok(Array.isArray(report.findings));
  assert.ok(report.findings.length > 0);
  assert.equal(report.report_schema_version, 2);
  for (const finding of report.findings) {
    assert.ok(finding.explanation, 'todo achado deve trazer explicação');
    assert.equal(typeof finding.explanation.plain_title, 'string');
    assert.ok(finding.explanation.next_steps.length > 0);
    assert.equal(typeof finding.explanation.scope, 'string');
  }
});

test('CLI E2E — formatos legíveis explicam a ordem e o próximo passo sem mudar o JSON', () => {
  const root = fixture('dependencies');
  const json = runCli(['audit', root, '--format', 'json']);
  const text = runCli(['audit', root, '--format', 'text']);
  const markdown = runCli(['audit', root, '--format', 'markdown']);
  for (const run of [json, text, markdown]) {
    assert.equal(run.code, 1, run.stderr);
  }

  const report = JSON.parse(json.stdout);
  assert.ok(report.findings.length > 0);
  assert.ok(!json.stdout.includes('Por onde começar'));
  assert.ok(!json.stdout.includes('Próximo passo'));
  assert.match(text.stdout, /Por onde começar:/);
  assert.match(text.stdout, /não é nota de prioridade/);
  assert.match(text.stdout, /Próximo passo: .+/);
  assert.match(markdown.stdout, /## Por onde começar/);
  assert.match(markdown.stdout, /\*\*Próximo passo:\*\* .+/);
  assert.ok(text.stdout.indexOf('Por onde começar:') < text.stdout.indexOf('Achados:\n'));
  assert.ok(markdown.stdout.indexOf('## Por onde começar') < markdown.stdout.indexOf('## Achados'));

  for (const finding of report.findings) {
    assert.ok(text.stdout.includes(finding.id), `texto sem o id ${finding.id}`);
    assert.ok(markdown.stdout.includes(finding.id), `Markdown sem o id ${finding.id}`);
    assert.ok(text.stdout.includes(finding.rule_id));
    assert.ok(markdown.stdout.includes(finding.rule_id));
  }
});

test('CLI E2E — contrato v3 apresenta exceções sem achados ocultos', () => {
  const run = runCli(['audit', fixture('contract_v3'), '--format', 'json']);
  assert.equal(run.code, 0, run.stderr);
  const report = JSON.parse(run.stdout);
  assert.equal(report.mode, 'compliance');
  assert.equal(report.contract.schema_version, 3);
  assert.ok(Array.isArray(report.findings));
  assert.equal(report.findings.length, 0);
  assert.ok(Array.isArray(report.exceptions_applied));
  assert.equal(report.exceptions_applied.length, 2);
  assert.ok(report.exceptions_applied.some((item) => item.rule === 'dep.domain_not_allowed'));
  assert.ok(report.limitations.some((line) => line.startsWith('exceção aplicada:')));
});

test('CLI E2E — diff salvo é aplicado sem executar Git', () => {
  const patch = path.join(tempDir('diff'), 'changes.patch');
  writeFileSync(
    patch,
    'diff --git a/web/app.ts b/web/app.ts\n--- a/web/app.ts\n+++ b/web/app.ts\n@@ -1 +1 @@\n-old\n+new\n',
  );
  try {
    const run = runCli(['audit', fixture('discovery_candidates'), '--format', 'json', '--diff', patch]);
    assert.equal(run.code, 0, run.stderr);
    assert.match(run.stdout, /--diff não filtrou achados/);
    const report = JSON.parse(run.stdout);
    assert.equal(report.mode, 'discovery');
  } finally {
    rmSync(path.dirname(patch), { recursive: true, force: true });
  }
});

test('CLI E2E — histórico registra descoberta e consulta o banco', () => {
  const root = tempDir('history');
  const database = path.join(root, 'auditor.db');
  try {
    const record = runCli([
      'history',
      '--database',
      database,
      'record',
      fixture('discovery_no_contract'),
    ]);
    assert.equal(record.code, 0, record.stderr);
    assert.match(record.stdout, /Modo: descoberta/);

    const list = runCli(['history', '--database', database, 'list']);
    assert.equal(list.code, 0, list.stderr);
    assert.match(list.stdout, /descoberta/);
    assert.ok(existsSync(database));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('CLI E2E — contexto vem do núcleo, é local e não grava no projeto', () => {
  const root = tempDir('context');
  const project = path.join(root, 'projeto');
  try {
    cpSync(fixture('checkup_cycle'), project, { recursive: true });
    const before = fileList(project);
    const run = runCli(['context', project, '--checkup']);

    assert.equal(run.code, 0, run.stderr);
    assert.match(run.stdout, /# Contexto para IA/);
    assert.match(run.stdout, /Revise antes de copiar: nada foi enviado automaticamente/);
    assert.match(run.stdout, /segredos óbvios mascarados/);
    assert.match(run.stdout, /checkup\.cycle/);
    assert.match(run.stdout, /Não altere arquivos/);
    assert.deepEqual(fileList(project), before, 'contexto não pode criar arquivos');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('CLI E2E — contexto seleciona um achado e recusa identificador inexistente', () => {
  const project = fixture('checkup_cycle');
  const reportRun = runCli(['checkup', project, '--format', 'json']);
  assert.equal(reportRun.code, 0, reportRun.stderr);
  const report = JSON.parse(reportRun.stdout);
  assert.ok(report.findings.length > 0);

  const id = report.findings[0].id;
  const one = runCli(['context', project, '--checkup', '--finding', id]);
  assert.equal(one.code, 0, one.stderr);
  assert.ok(one.stdout.includes(`Identificador: ${id}`));
  assert.match(one.stdout, /Achados incluídos: 1 de 1/);

  const missing = runCli(['context', project, '--checkup', '--finding', 'inexistente']);
  assert.equal(missing.code, 2);
  assert.match(missing.stderr, /achado não encontrado/);
});

test('CLI E2E — descoberta não inventa contexto de achado', () => {
  const run = runCli(['context', fixture('discovery_no_contract')]);
  assert.equal(run.code, 0, run.stderr);
  assert.match(run.stdout, /Modo descoberta: não há achados/);
});

test('CLI E2E — check-up mostra observações de fronteira em texto e Markdown', () => {
  const project = fixture('checkup_declared_boundary_cross');

  const text = runCli(['checkup', project, '--format', 'text']);
  assert.equal(text.code, 0, text.stderr);
  assert.match(text.stdout, /O que foi identificado:/);
  assert.match(text.stdout, /Pontos para revisão: 1 dependência\(s\) declarada\(s\)/);
  assert.match(text.stdout, /@demo\/web declara @demo\/api/);

  const markdown = runCli(['checkup', project, '--format', 'markdown']);
  assert.equal(markdown.code, 0, markdown.stderr);
  assert.match(markdown.stdout, /### O que foi identificado/);
  assert.match(markdown.stdout, /Pontos para revisão: 1 dependência\(s\) declarada\(s\)/);
  assert.match(markdown.stdout, /@demo\/web declara @demo\/api/);
});
