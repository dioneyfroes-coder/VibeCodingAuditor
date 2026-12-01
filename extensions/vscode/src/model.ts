//! Modelo de transporte e conversão pura do relatório do núcleo.
//!
//! Este arquivo não importa a API do VS Code para poder ser testado com o
//! executor nativo do Node. A extensão apenas transforma os descritores aqui
//! produzidos em `vscode.Diagnostic`.

/// Severidade conforme serializada pelo núcleo.
export type Severity = 'error' | 'warning' | 'info' | 'needs_review';

/// Classificação usada pelo VS Code, sem dependência da API do editor.
export type DiagnosticSeverityName = 'error' | 'warning' | 'information';

/// Modo explícito serializado pela CLI.
export type ExecutionModeName = 'checkup' | 'discovery' | 'compliance';

/// Estado do contrato serializado pela CLI.
export type ContractStatus =
  | { status: 'missing' }
  | { status: 'present'; schema_version: number };

/// Classificação orientada a pessoas, derivada pelo núcleo.
export type FindingKindName = 'confirmed' | 'attention' | 'needs_review' | 'info';

/// Explicação estruturada produzida pelo núcleo; ausente em relatórios antigos.
export interface FindingExplanation {
  plain_title: string;
  kind: FindingKindName;
  observed: string;
  meaning: string;
  why_it_matters: string;
  next_steps: string[];
  review_before_changing: string;
  scope: string;
}

/// Resultado de uma verificação independente de contrato, classificado pelo núcleo.
export type CheckupStatus = 'no_findings' | 'needs_review' | 'not_verified';

/// Verificação exibida pelo check-up rápido.
export interface CheckupCheck {
  id: string;
  label: string;
  status: CheckupStatus;
  detail: string;
  finding_count: number;
}

/// Seção aditiva presente somente em relatórios do check-up.
export interface CheckupSection {
  checks: CheckupCheck[];
  limitations: string[];
  observations?: string[];
}

/// Achado devolvido por `auditor-cli audit --format json`.
export interface Finding {
  id: string;
  rule_id: string;
  severity: Severity;
  title: string;
  message: string;
  path: string;
  line_start: number | null;
  line_end: number | null;
  evidence: string | null;
  expected: string;
  suggestion: string;
  confidence: string | null;
  explanation?: FindingExplanation;
}

/// Dispensa aplicada pelo núcleo, preservada para exibição humana.
export interface AppliedException {
  rule: string;
  rule_id: string;
  from: string;
  to: string;
  path: string | null;
  justification: string;
  expires_on: string | null;
  finding_id: string;
  finding_path: string;
  finding_line: number | null;
}

/// Contagens devolvidas pelo núcleo.
export interface ReportSummary {
  files_included: number;
  files_skipped: number;
  modules: number;
  packages: number;
  edges: number;
  findings: number;
  errors: number;
  warnings: number;
  infos: number;
  needs_review: number;
}

/// Cobertura devolvida pela CLI; campos ausentes em relatórios antigos.
export interface CoverageView {
  code_files_included: number;
  code_files_analyzed: number;
  code_files_not_analyzed?: number;
  partial?: boolean;
  unsupported_code_extensions?: { extension: string; files: number }[];
}

/// Relatório completo devolvido pela CLI.
export interface AuditReport {
  project: string;
  schema_version: number;
  report_schema_version?: number;
  summary: ReportSummary;
  findings: Finding[];
  limitations: string[];
  coverage?: CoverageView;
  /// Dispensas aplicadas pelo núcleo; ausentes em relatórios legados.
  exceptions_applied?: AppliedException[];
  /// Campos aditivos da CLI atual; ausentes em relatórios legados.
  mode?: ExecutionModeName;
  contract?: ContractStatus;
  checkup?: CheckupSection;
}

/// Relação observada na descoberta, classificada somente pelo núcleo.
export interface ObservedDependency {
  source: string;
  target: string;
  resolution: string;
  /// Arquivo do inventário quando o núcleo resolveu a relação sem ambiguidade.
  resolved_path?: string | null;
  detail: string;
  line: number | null;
  evidence: string | null;
}

/// Papel provável de um componente, classificado somente pelo núcleo.
export type ComponentRole =
  | 'frontend'
  | 'backend'
  | 'api'
  | 'full_stack'
  | 'library'
  | 'cli'
  | 'desktop_app'
  | 'worker'
  | 'shared'
  | 'unknown';

/// Confiança qualitativa já serializada pelo núcleo.
export type ComponentConfidence = 'alta' | 'média' | 'baixa' | 'não determinada';

/// Origem da hipótese sobre um componente.
export type ComponentOrigin = 'declared_package' | 'inferred_directory';

/// Responsabilidade provável de um diretório, com evidência e ressalvas do núcleo.
export interface DirectoryResponsibility {
  path: string;
  candidates: string[];
  confidence: ComponentConfidence;
  confidence_detail: string;
  evidence: string[];
  limitations: string[];
}

/// Sinal de ecossistema observado pelo núcleo.
export interface EcosystemSignal {
  name: string;
  kind: string;
  evidence: string[];
  limitations: string[];
}

/// Componente reconhecido na topologia aditiva da descoberta.
export interface ComponentObservation {
  id: string;
  name: string;
  origin: ComponentOrigin;
  paths: string[];
  roles: ComponentRole[];
  role_confidence: ComponentConfidence;
  role_confidence_detail?: string;
  ecosystem_signals?: EcosystemSignal[];
  directory_responsibilities?: DirectoryResponsibility[];
  evidence: string[];
  limitations: string[];
}

/// Topologia aditiva devolvida pela CLI.
export interface ComponentTopology {
  components: ComponentObservation[];
  limitations: string[];
}

/// Relação entre processos observada pelo núcleo, sem força de regra.
export interface IntegrationObservation {
  component: string;
  kind: string;
  source: string;
  target: string;
  line: number | null;
  evidence: string;
  state: string;
  detail: string;
}

/// Material de descoberta devolvido pela CLI, sem conclusões de conformidade.
export interface DiscoveryCandidates {
  candidate_modules: unknown[];
  observed_dependencies: ObservedDependency[];
  ambiguities: unknown[];
  languages: unknown[];
  component_topology?: ComponentTopology;
  integrations?: IntegrationObservation[];
  limitations: string[];
}

/// Execução de conformidade, com diagnósticos preservados.
export interface ComplianceRun extends AuditReport {
  mode: 'compliance';
  contract: { status: 'present'; schema_version: number };
}

/// Execução de descoberta, exibida como informação.
export interface DiscoveryRun {
  mode: 'discovery';
  contract: { status: 'missing' };
  candidates: DiscoveryCandidates;
}

/// Execução do check-up rápido: achados de revisão, nunca violações diagnosticadas.
export interface CheckupRun extends AuditReport {
  mode: 'checkup';
  contract: { status: 'missing' };
  checkup: CheckupSection;
}

/// Forma discriminada da resposta da CLI.
export type CliRun = ComplianceRun | DiscoveryRun | CheckupRun;

/// Intervalo zero-indexado pronto para `vscode.Range`.
export interface DiagnosticRange {
  startLine: number;
  startCharacter: number;
  endLine: number;
  endCharacter: number;
}

/// Descritor de diagnóstico independente da API do VS Code.
export interface DiagnosticDescriptor {
  path: string;
  range: DiagnosticRange;
  severity: DiagnosticSeverityName;
  code: string;
  message: string;
}

/// Converte a severidade do núcleo para a severidade do editor.
///
/// `needs_review` vira aviso porque exige decisão humana, mas não é uma
/// violação comprovada; `info` permanece informativo.
export function severityToDiagnosticSeverity(severity: Severity): DiagnosticSeverityName {
  switch (severity) {
    case 'error':
      return 'error';
    case 'warning':
    case 'needs_review':
      return 'warning';
    case 'info':
      return 'information';
    default:
      return 'warning';
  }
}

/// Reduz uma frase para o painel Problems sem alterar o dado de origem.
function shorten(text: string, limit: number): string {
  const clean = text.replace(/\s+/g, ' ').trim();
  return clean.length > limit ? `${clean.slice(0, limit - 1)}…` : clean;
}

/// Rótulo curto da severidade já classificada pelo núcleo.
export function severityLabel(severity: Severity): string {
  switch (severity) {
    case 'error':
      return 'erro';
    case 'warning':
      return 'aviso';
    case 'needs_review':
      return 'revisão necessária';
    case 'info':
      return 'informação';
  }
}

/// Mensagem curta do Problems: problema em linguagem clara e id rastreável.
///
/// Regra, severidade, arquivo e linha continuam nos campos do diagnóstico.
/// Evidência, esperado e sugestão ficam no painel de detalhes, não aqui.
export function diagnosticMessage(finding: Finding): string {
  const title = finding.explanation?.plain_title ?? finding.title;
  const meaning = finding.explanation?.meaning ?? finding.message;
  return `[${finding.id}] ${shorten(title, 80)} — ${shorten(meaning, 180)}`;
}

/// Rótulo do seletor de achados, com o título simples quando existir.
export function findingPickLabel(finding: Finding): string {
  return `[${severityLabel(finding.severity)}] ${finding.explanation?.plain_title ?? finding.title}`;
}

/// Local estável do achado, derivado somente dos campos serializados.
function findingLocation(finding: Finding): string {
  if (finding.line_start === null) {
    return finding.path;
  }
  const end = finding.line_end;
  const suffix = end === null || end === finding.line_start ? '' : `-${end}`;
  return `${finding.path}:${finding.line_start}${suffix}`;
}

/// Aviso de cobertura parcial, com o mesmo significado da CLI e da desktop.
export function coverageNotice(coverage: CoverageView | undefined): string | null {
  if (!coverage || (!coverage.partial && !coverage.code_files_not_analyzed)) {
    return null;
  }
  return 'Cobertura parcial: nem todo o código foi analisado. "Nenhum problema encontrado" vale somente para os arquivos analisados.';
}

/// Converte linhas 1-based do relatório para o intervalo 0-based do editor.
export function diagnosticRange(finding: Finding): DiagnosticRange {
  const startLine = Math.max(0, (finding.line_start ?? 1) - 1);
  const endLine = Math.max(startLine, (finding.line_end ?? finding.line_start ?? 1) - 1);
  return {
    startLine,
    startCharacter: 0,
    endLine,
    endCharacter: Number.MAX_SAFE_INTEGER,
  };
}

/// Converte todos os achados do relatório em descritores de diagnóstico.
export function buildDiagnostics(report: AuditReport): DiagnosticDescriptor[] {
  return report.findings.map((finding) => ({
    path: finding.path,
    range: diagnosticRange(finding),
    severity: severityToDiagnosticSeverity(finding.severity),
    code: finding.rule_id,
    message: diagnosticMessage(finding),
  }));
}

/// Dispensas aplicadas, exibidas como informação e nunca como ocultação de achado.
export function exceptionMessages(report: AuditReport, limit = 8): string[] {
  return (report.exceptions_applied ?? []).slice(0, limit).map((exception) =>
    `exceção aplicada: ${exception.rule} ${exception.from} → ${exception.to} — ${exception.justification} (${exception.rule_id}: ${exception.finding_path})`,
  );
}

/// Objeto JSON simples, sem interpretar regras nem conteúdo de arquivos.
function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/// Interpreta a resposta da CLI pelo modo explícito, sem gerar regras locais.
export function parseCliRun(value: unknown): CliRun {
  if (!isRecord(value)) {
    throw new Error('Resposta da CLI inválida: esperado um objeto.');
  }
  const mode = value.mode;
  if (mode === 'discovery') {
    const contract = value.contract;
    const candidates = value.candidates;
    if (
      !isRecord(contract) ||
      contract.status !== 'missing' ||
      !isRecord(candidates) ||
      !Array.isArray(candidates.observed_dependencies) ||
      !Array.isArray(candidates.limitations)
    ) {
      throw new Error('Resposta de descoberta sem candidatos válidos.');
    }
    return value as unknown as DiscoveryRun;
  }
  if (mode === 'checkup') {
    if (!Array.isArray(value.findings) || !isRecord(value.summary) || !isRecord(value.checkup)) {
      throw new Error('Resposta de check-up sem resumo ou verificações válidas.');
    }
    return value as unknown as CheckupRun;
  }
  if (mode !== 'compliance' && mode !== undefined) {
    throw new Error(`Modo desconhecido na resposta da CLI: ${String(mode)}`);
  }
  if (!Array.isArray(value.findings) || !isRecord(value.summary)) {
    throw new Error('Relatório de conformidade inválido.');
  }
  const contract =
    isRecord(value.contract) && value.contract.status === 'present'
      ? { status: 'present' as const, schema_version: Number(value.contract.schema_version) }
      : { status: 'present' as const, schema_version: Number(value.schema_version) };
  return { ...value, mode: 'compliance', contract } as unknown as ComplianceRun;
}

/// Rótulo neutro da classificação feita pelo núcleo na descoberta.
function resolutionLabel(resolution: string): string {
  switch (resolution) {
    case 'resolved':
      return 'resolvida';
    case 'unresolved':
      return 'não resolvida';
    case 'external':
      return 'externa';
    case 'ambiguous':
      return 'ambígua';
    default:
      return resolution;
  }
}

const ROLE_LABELS: Record<ComponentRole, string> = {
  frontend: 'interface (frontend)',
  backend: 'servidor (backend)',
  api: 'API',
  full_stack: 'interface e servidor no mesmo pacote (full-stack)',
  library: 'biblioteca reutilizável',
  cli: 'programa de linha de comando (CLI)',
  desktop_app: 'aplicação desktop',
  worker: 'processamento em segundo plano (worker)',
  shared: 'código compartilhado',
  unknown: 'papel não determinado',
};

const CONFIDENCE_LABELS: Record<ComponentConfidence, string> = {
  alta: 'confiança alta',
  média: 'confiança média',
  baixa: 'confiança baixa',
  'não determinada': 'confiança não determinada',
};

const ORIGIN_LABELS: Record<ComponentOrigin, string> = {
  declared_package: 'confirmado por manifesto declarado',
  inferred_directory: 'hipótese por agrupamento de diretório',
};

const INTEGRATION_STATE_LABELS: Record<string, string> = {
  matched: 'confirmada localmente',
  probable: 'provável, mas ainda precisa de revisão',
  external: 'aponta para endereço externo',
  unresolved: 'não confirmada localmente',
  ambiguous: 'ambígua (mais de uma possibilidade)',
  needs_review: 'precisa de revisão',
};

/// Apresenta a topologia e as relações já classificadas pelo núcleo.
/// Nenhuma regra é avaliada aqui e nenhuma hipótese vira diagnóstico.
export function discoveryStructureLines(run: DiscoveryRun, limit = 8): string[] {
  const lines: string[] = [];
  const components = run.candidates.component_topology?.components ?? [];
  for (const component of components.slice(0, limit)) {
    const paths = component.paths.length > 0 ? component.paths.join(', ') : 'raiz';
    const roles =
      component.roles.length === 0
        ? ROLE_LABELS.unknown
        : component.roles.map((role) => ROLE_LABELS[role] ?? role).join(', ');
    lines.push(
      `Parte ${component.name} (${paths}): ${roles}; ${CONFIDENCE_LABELS[component.role_confidence] ?? component.role_confidence}; ${ORIGIN_LABELS[component.origin] ?? component.origin}.`,
    );
  }
  for (const integration of (run.candidates.integrations ?? []).slice(0, limit)) {
    const state = INTEGRATION_STATE_LABELS[integration.state] ?? integration.state;
    lines.push(`Relação ${integration.target}: ${state}. Evidência: ${integration.source}.`);
  }
  return lines;
}

/// Mensagens informativas da descoberta; nenhuma é um diagnóstico de violação.
export function discoveryMessages(run: DiscoveryRun, limit = 8): string[] {
  const messages = [
    'Pasta sem auditor.toml: modo de descoberta; nenhuma violação foi classificada.',
  ];
  messages.push(...discoveryStructureLines(run, limit));
  for (const dependency of run.candidates.observed_dependencies.slice(0, limit)) {
    messages.push(
      `${dependency.source} → ${dependency.target} [${resolutionLabel(dependency.resolution)}]`,
    );
  }
  messages.push(...run.candidates.limitations);
  messages.push(
    'Abra o projeto no aplicativo desktop e use o Architecture Builder para criar auditor.toml.',
  );
  return messages;
}

/// Mensagens informativas do check-up, sem transformar revisão em diagnóstico.
export function checkupMessages(run: CheckupRun): string[] {
  const messages = ['Check-up rápido: verificações que não usam contrato aprovado.'];
  for (const observation of run.checkup.observations ?? []) {
    messages.push(`Identificado: ${observation}`);
  }
  for (const check of run.checkup.checks) {
    messages.push(
      `${check.label}: ${check.status} — ${check.finding_count} ${
        check.finding_count === 1 ? 'achado' : 'achados'
      } — ${check.detail}`,
    );
  }
  messages.push(...run.checkup.limitations);
  return messages;
}

/// Indica se a execução pode alimentar o painel de diagnósticos do editor.
export function hasViolationDiagnostics(run: CliRun): run is ComplianceRun {
  return run.mode === 'compliance';
}

/// Resumo curto para a barra de status e mensagens do editor.
export function runSummaryMessage(run: CliRun): string {
  if (run.mode === 'checkup') {
    const reviews = run.summary.needs_review;
    return `${reviews} ${reviews === 1 ? 'item a revisar' : 'itens a revisar'} · sem usar contrato`;
  }
  if (run.mode === 'discovery') {
    const count = run.candidates.observed_dependencies.length;
    return `${count} ${count === 1 ? 'relação observada' : 'relações observadas'} · sem contrato`;
  }
  const count = run.summary.findings;
  const parts = [`${count} ${count === 1 ? 'achado' : 'achados'}`];
  const waivers = run.exceptions_applied?.length ?? 0;
  if (waivers > 0) {
    parts.push(`${waivers} ${waivers === 1 ? 'exceção aplicada' : 'exceções aplicadas'}`);
  }
  return parts.join(' · ');
}

/// Rótulo do modo, idêntico ao significado usado por CLI e desktop.
export function modeLabel(run: CliRun): string {
  if (run.mode === 'checkup') {
    return 'check-up rápido (sem usar contrato)';
  }
  return run.mode === 'discovery'
    ? 'descoberta (sem contrato)'
    : `conformidade (contrato v${run.contract.schema_version})`;
}

/// Explicação completa em Markdown para o painel de detalhes da extensão.
///
/// Todo o conteúdo vem do relatório da CLI. Esta função apenas organiza campos
/// já classificados pelo núcleo; nenhuma regra ou severidade é recalculada.
export function findingDetailMarkdown(
  finding: Finding,
  run: ComplianceRun | CheckupRun,
): string {
  const explanation = finding.explanation;
  const lines: string[] = [
    `# ${explanation?.plain_title ?? finding.title}`,
    '',
    `Projeto: ${run.project}`,
    `Modo: ${modeLabel(run)}`,
    `Classificação: ${severityLabel(finding.severity)}`,
    '',
    '## Identificação',
    `Regra técnica: \`${finding.rule_id}\``,
    `Identificador: \`${finding.id}\``,
    `Local: \`${findingLocation(finding)}\``,
    '',
    '## Explicação',
  ];

  if (explanation) {
    lines.push(
      `O que foi visto: ${explanation.observed}`,
      `O que isso significa: ${explanation.meaning}`,
      `Por que importa: ${explanation.why_it_matters}`,
      `Próximos passos: ${explanation.next_steps.join(' ')}`,
      `Revise antes de mudar: ${explanation.review_before_changing}`,
      `Escopo: ${explanation.scope}`,
    );
  } else {
    lines.push(`O que foi visto: ${finding.message}`);
  }

  lines.push('', '## Evidência', '```text', finding.evidence ?? 'Nenhuma evidência registrada.', '```');
  lines.push(
    '',
    '## Encaminhamento',
    `Esperado: ${finding.expected}`,
    `Sugestão do núcleo: ${finding.suggestion}`,
    '',
    '## Fronteiras do relatório',
  );
  if (run.limitations.length === 0) {
    lines.push('- Nenhuma limitação registrada.');
  } else {
    for (const limitation of run.limitations) {
      lines.push(`- ${limitation}`);
    }
  }
  const notice = coverageNotice(run.coverage);
  if (notice) {
    lines.push(`- ${notice}`);
  }
  lines.push('', 'Texto gerado a partir do relatório da CLI; a extensão não reavaliou regras.');
  return lines.join('\n');
}
