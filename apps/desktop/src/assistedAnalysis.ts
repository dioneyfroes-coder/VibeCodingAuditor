/// Tipos e apresentação da análise assistida opcional, sem regras de auditoria.
///
/// Os formatos espelham o que `auditor-ai` serializa. Este módulo apenas
/// organiza o que foi recebido para revisão humana: não classifica arquitetura,
/// não aprova dependências e não decide envio.

import { BUILDER_CHOICES, type BuilderProfile } from './builderFlow.js';

/// Tarefas suportadas pelo crate isolado de IA.
export type AiTask =
  | 'document_summary'
  | 'pattern_recognition'
  | 'intent_implementation_comparison'
  | 'builder_profile_suggestion';

/// Origem de cada evidência incluída no pedido.
export type AiEvidenceKind = 'deterministic_fact' | 'documentation';

/// Configuração do único provedor MVP, sempre em loopback.
export interface AiProviderConfig {
  endpoint: string;
  model: string;
  timeout_ms: number;
  max_context_bytes: number;
}

/// Evidência determinística ou trecho mascarado efetivamente enviado.
export interface AiEvidence {
  id: string;
  kind: AiEvidenceKind;
  path?: string;
  lines?: string;
  text: string;
}

/// Pedido completo montado pelo núcleo de IA antes de qualquer envio.
export interface AiRequest {
  schema_version: number;
  task: AiTask;
  model: string;
  question: string;
  system_prompt: string;
  evidence: AiEvidence[];
  context_used_bytes: number;
  max_context_bytes: number;
  skipped_evidence: number;
  limitations: string[];
}

/// Prévia exibida antes da autorização explícita de envio.
export interface AiPreview {
  request: AiRequest;
  fingerprint: string;
  destination: string;
  processing: string;
}

/// Afirmação rastreável devolvida pelo provedor local.
export interface AiClaim {
  text: string;
  evidence_ids: string[];
  hypothesis: boolean;
}

/// Fonte verificada localmente contra o pedido enviado.
export interface AiSource {
  evidence_id: string;
  path?: string;
  lines?: string;
  kind: string;
  quote: string;
}

/// Seções em linguagem comum validadas localmente.
export interface AiContextualAnalysis {
  schema_version: number;
  task: AiTask;
  project_summary: AiClaim[];
  declared_architecture: AiClaim[];
  observed_structure: AiClaim[];
  compatibilities: AiClaim[];
  divergences: AiClaim[];
  hypotheses: AiClaim[];
  risks: AiClaim[];
  next_steps: string[];
  open_questions: string[];
  sources: AiSource[];
  limitations: string[];
  confidence: 'low' | 'medium' | 'high';
}

/// Análise com provedor, modelo e data preenchidos localmente.
export interface AssistedAnalysis {
  provider: string;
  model: string;
  executed_at_epoch_seconds: number;
  analysis: AiContextualAnalysis;
}

/// Sugestão fechada de perfil existente para o Architecture Builder.
export interface AiBuilderSuggestion {
  schema_version: number;
  task: 'builder_profile_suggestion';
  profile: BuilderProfile | null;
  rationale: AiClaim[];
  limitations: string[];
}

/// Sugestão com identificação local da execução.
export interface AssistedBuilderSuggestion {
  provider: string;
  model: string;
  executed_at_epoch_seconds: number;
  suggestion: AiBuilderSuggestion;
}

/// Aviso exibido antes de qualquer prévia ou envio.
export const ASSISTED_PRIVACY_NOTICE =
  'Análise assistida é opcional. Nada é enviado sem revisar a lista de documentos e trechos e confirmar explicitamente. Nesta fase o único destino permitido é um serviço de chat em loopback na própria máquina; nenhum modelo é iniciado automaticamente.';

/// Rótulos das tarefas disponíveis na interface.
export const AI_TASK_LABELS: Record<AiTask, string> = {
  document_summary: 'Resumir a documentação',
  pattern_recognition: 'Reconhecer padrões com evidência',
  intent_implementation_comparison: 'Comparar intenção e estrutura observada',
  builder_profile_suggestion: 'Sugerir perfil ao Builder',
};

/// Perguntas padrão, editáveis pela pessoa antes da prévia.
export const AI_TASK_QUESTIONS: Record<Exclude<AiTask, 'builder_profile_suggestion'>, string> = {
  document_summary: 'O que a documentação diz que o projeto faz?',
  pattern_recognition: 'Que padrão arquitetural é sustentado pelas evidências enviadas?',
  intent_implementation_comparison:
    'Como a intenção documentada se compara com a estrutura observada?',
};

/// Natureza de uma afirmação, apenas para apresentação.
export type ClaimKind = 'fact' | 'hypothesis' | 'unknown';

const UNKNOWN_MARKER = 'não foi possível determinar';

/// Distingue fato citado, hipótese e "não foi possível determinar".
export function claimKind(claim: AiClaim): ClaimKind {
  if (claim.text.trim().toLocaleLowerCase('pt-BR').includes(UNKNOWN_MARKER)) {
    return 'unknown';
  }
  return claim.hypothesis || claim.evidence_ids.length === 0 ? 'hypothesis' : 'fact';
}

/// Rótulo legível da natureza da afirmação.
export function claimKindLabel(kind: ClaimKind): string {
  switch (kind) {
    case 'fact':
      return 'Afirmação com fonte';
    case 'hypothesis':
      return 'Hipótese';
    case 'unknown':
      return 'Não determinado';
  }
}

/// Rótulo da origem da evidência.
export function evidenceKindLabel(kind: AiEvidenceKind): string {
  return kind === 'documentation' ? 'Documentação' : 'Fato determinístico';
}

/// Natureza da afirmação conforme as fontes citadas, apenas para apresentação.
export type ClaimOrigin = 'declared' | 'observed' | 'mixed' | 'hypothesis' | 'unknown';

/// Distingue declaração documental, fato observado, hipótese e não determinado.
///
/// As fontes são verificadas localmente por `auditor-ai` antes de chegar aqui;
/// nenhuma interpretação nova é feita na interface.
export function claimOrigin(claim: AiClaim, sources: AiSource[]): ClaimOrigin {
  const kind = claimKind(claim);
  if (kind === 'unknown') {
    return 'unknown';
  }
  if (kind === 'hypothesis') {
    return 'hypothesis';
  }
  const kinds = new Set(
    sources
      .filter((source) => claim.evidence_ids.includes(source.evidence_id))
      .map((source) => source.kind),
  );
  if (kinds.has('documentation') && kinds.has('deterministic_fact')) {
    return 'mixed';
  }
  if (kinds.has('documentation')) {
    return 'declared';
  }
  if (kinds.has('deterministic_fact')) {
    return 'observed';
  }
  return 'hypothesis';
}

/// Rótulo legível da origem de uma afirmação.
export function claimOriginLabel(origin: ClaimOrigin): string {
  switch (origin) {
    case 'declared':
      return 'Declaração documental';
    case 'observed':
      return 'Fato observado';
    case 'mixed':
      return 'Declaração documental e fato observado';
    case 'hypothesis':
      return 'Hipótese';
    case 'unknown':
      return 'Não foi possível determinar';
  }
}

/// Rótulo da confiança qualitativa devolvida com a análise.
export function confidenceLabel(confidence: AiContextualAnalysis['confidence']): string {
  return { low: 'baixa', medium: 'média', high: 'alta' }[confidence];
}

/// Rótulo de um perfil aceito pelo núcleo, sem criar perfis novos.
export function builderProfileLabel(profile: BuilderProfile | null): string {
  if (profile === null) {
    return 'Não foi possível determinar um perfil';
  }
  const choice = BUILDER_CHOICES.find((item) => item.profile === profile);
  return choice ? `${choice.label} (${profile})` : profile;
}

/// Limite de caracteres exibido por trecho na revisão da prévia.
const PREVIEW_TEXT_LIMIT = 260;

/// Trecho truncado apenas para exibição; o pedido completo vem do Rust.
export function previewText(text: string): string {
  const normalized = text.replace(/\s+/g, ' ').trim();
  return normalized.length > PREVIEW_TEXT_LIMIT
    ? `${normalized.slice(0, PREVIEW_TEXT_LIMIT)}…`
    : normalized;
}

/// Linhas legíveis dos documentos e fatos que seriam enviados.
export function previewEvidenceLines(request: AiRequest): string[] {
  return request.evidence.map((item) => {
    const location = item.path
      ? `${item.path}${item.lines ? ` (${item.lines})` : ''}`
      : 'resumo determinístico';
    return `${evidenceKindLabel(item.kind)} — ${location} [${item.id}]: ${previewText(item.text)}`;
  });
}

/// Resumo da prévia, com destino, bytes, exclusões e impressão digital.
export function previewSummaryLines(preview: AiPreview): string[] {
  const request = preview.request;
  const docs = request.evidence.filter((item) => item.kind === 'documentation').length;
  const facts = request.evidence.length - docs;
  return [
    `Destino: ${preview.destination}`,
    `Processamento: ${preview.processing === 'local' ? 'local (sem serviço externo)' : preview.processing}`,
    `Tarefa: ${AI_TASK_LABELS[request.task]}`,
    `Pergunta: ${request.question}`,
    `Evidências: ${docs} ${docs === 1 ? 'trecho de documentação' : 'trechos de documentação'} e ${facts} ${facts === 1 ? 'fato determinístico' : 'fatos determinísticos'}`,
    `Tamanho: ${request.context_used_bytes} de ${request.max_context_bytes} bytes permitidos`,
    `Trechos deixados de fora pelo limite: ${request.skipped_evidence}`,
    `Impressão digital do conteúdo: ${preview.fingerprint}`,
    ...request.limitations.map((item) => `Ressalva: ${item}`),
  ];
}

/// Seções da análise em linguagem comum, na ordem definida pelo schema.
export function analysisSections(
  analysis: AiContextualAnalysis,
): Array<{ title: string; claims: AiClaim[] }> {
  return [
    { title: 'O que o projeto faz', claims: analysis.project_summary },
    { title: 'Arquitetura declarada', claims: analysis.declared_architecture },
    { title: 'Estrutura observada', claims: analysis.observed_structure },
    { title: 'Compatibilidades', claims: analysis.compatibilities },
    { title: 'Divergências', claims: analysis.divergences },
    { title: 'Hipóteses', claims: analysis.hypotheses },
    { title: 'Riscos e impactos', claims: analysis.risks },
  ];
}

/// Identificação legível de uma fonte citada.
export function sourceLabel(source: AiSource): string {
  if (source.path) {
    return source.lines ? `${source.path} (${source.lines})` : source.path;
  }
  return source.evidence_id;
}

/// Data legível da execução, preenchida localmente.
export function executionDate(epochSeconds: number): string {
  return new Date(epochSeconds * 1000).toLocaleString('pt-BR');
}

/// Texto copiável/exportável da análise, sempre com fontes e limitações.
export function assistedAnalysisText(assisted: AssistedAnalysis): string {
  const analysis = assisted.analysis;
  const lines = [
    'Análise assistida (revisão humana obrigatória)',
    `Provedor: ${assisted.provider}`,
    `Modelo: ${assisted.model}`,
    `Executado em: ${executionDate(assisted.executed_at_epoch_seconds)}`,
    `Tarefa: ${AI_TASK_LABELS[analysis.task]}`,
    `Confiança qualitativa: ${confidenceLabel(analysis.confidence)}`,
    '',
  ];
  for (const section of analysisSections(analysis)) {
    lines.push(section.title);
    for (const claim of section.claims) {
      const sources = claim.evidence_ids.length > 0 ? ` [${claim.evidence_ids.join(', ')}]` : '';
      lines.push(`- (${claimOriginLabel(claimOrigin(claim, analysis.sources))}) ${claim.text}${sources}`);
    }
    lines.push('');
  }
  lines.push('Próximos passos');
  for (const step of analysis.next_steps) {
    lines.push(`- ${step}`);
  }
  lines.push('', 'Perguntas em aberto');
  for (const question of analysis.open_questions) {
    lines.push(`- ${question}`);
  }
  lines.push('', 'Fontes');
  for (const source of analysis.sources) {
    lines.push(`- ${source.evidence_id} — ${sourceLabel(source)}: "${source.quote}"`);
  }
  lines.push('', 'Limitações');
  for (const limitation of analysis.limitations) {
    lines.push(`- ${limitation}`);
  }
  return lines.join('\n');
}

/// Texto copiável da sugestão de perfil ao Builder.
export function builderSuggestionText(assisted: AssistedBuilderSuggestion): string {
  const suggestion = assisted.suggestion;
  const lines = [
    'Sugestão assistida de perfil (não aplicada automaticamente)',
    `Provedor: ${assisted.provider}`,
    `Modelo: ${assisted.model}`,
    `Executado em: ${executionDate(assisted.executed_at_epoch_seconds)}`,
    `Perfil sugerido: ${builderProfileLabel(suggestion.profile)}`,
    '',
    'Justificativa',
  ];
  for (const claim of suggestion.rationale) {
    const sources = claim.evidence_ids.length > 0 ? ` [${claim.evidence_ids.join(', ')}]` : '';
    lines.push(`- (${claimKindLabel(claimKind(claim))}) ${claim.text}${sources}`);
  }
  lines.push('', 'Limitações');
  for (const limitation of suggestion.limitations) {
    lines.push(`- ${limitation}`);
  }
  return lines.join('\n');
}
