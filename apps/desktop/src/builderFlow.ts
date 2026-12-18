/// Helpers puros do assistente de arquitetura.
///
/// Este módulo apenas organiza o estado enviado pelo núcleo e as escolhas do
/// usuário. Nenhuma regra de auditoria, validação ou serialização é feita aqui.

export type BuilderProfile = 'modular_monolith' | 'layered_monolith' | 'clean_hexagonal';

export interface DraftModule {
  name: string;
  path: string;
  responsibility: string;
  allowed_dependencies: string[];
  rejected_dependencies: string[];
  evidence: string[];
  needs_confirmation: boolean;
}

export interface DraftLayer {
  name: string;
  modules: string[];
  allowed_dependencies: string[];
}

/// Domínio opcional do rascunho, representável no schema v3.
export interface DraftDomain {
  name: string;
  modules: string[];
  allowed_dependencies: string[];
}

/// Regra declarativa do rascunho; texto livre nunca é interpretado como política.
export interface DraftRule {
  id: string;
  scope: 'module' | 'layer' | 'domain';
  from: string;
  to: string;
  severity: 'error' | 'needs_review';
  justification: string;
}

/// Dispensa localizada do rascunho, sempre visível depois de aplicada.
export interface DraftException {
  rule: string;
  from: string;
  to: string;
  path?: string;
  justification: string;
  expires_on?: string;
}

export interface AmbiguityResolution {
  subject: string;
  detail: string;
  choice: string | null;
}

/// Formato externamente marcado produzido por `PendingDecisionKind` no núcleo.
export type PendingDecisionKind =
  | { confirm_module: { name: string } }
  | { resolve_ambiguity: { subject: string; detail: string; options: string[] } }
  | {
      decide_dependency: { source: string; target: string; module: string };
    };

export interface PendingDecision {
  kind: PendingDecisionKind;
  detail: string;
}

/// Item pronto para decisão humana, sem recomputar globs nem regras.
export interface ObservedDecisionItem {
  source: string;
  target: string;
  detail: string;
  resolution: string;
  line: number | null;
  evidence: string | null;
  /// Módulo informado pelo núcleo quando a origem é única.
  moduleName: string | null;
  /// Assunto da ambiguidade de origem, quando o núcleo não encontrou módulo único.
  ambiguitySubject: string | null;
  /// Detalhe usado pelo núcleo para distinguir ambiguidades com o mesmo assunto.
  ambiguityDetail: string | null;
  /// Opções de módulo de origem informadas pelo núcleo.
  options: string[];
  /// Escolha já registrada no rascunho.
  selected: string | null;
}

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

export interface Ambiguity {
  subject: string;
  detail: string;
  options: string[];
}

export interface ContractDraft {
  project_name: string;
  include: string[];
  exclude: string[];
  style: string;
  profile: BuilderProfile;
  modules: DraftModule[];
  observed_dependencies: ObservedDependency[];
  discovered_ambiguities: Ambiguity[];
  resolved_ambiguities: AmbiguityResolution[];
  layers: DraftLayer[];
  domains: DraftDomain[];
  exceptions: DraftException[];
  rules: DraftRule[];
  pending_decisions: PendingDecision[];
}

export interface ValidationIssue {
  code: string;
  message: string;
  step: BuilderStep['id'];
  field?: string | null;
  subject?: string | null;
}

export interface ValidationResult {
  valid: boolean;
  errors: string[];
  identity: string | null;
  /** Metadados aditivos para navegação; clientes antigos podem ignorar. */
  issues?: ValidationIssue[];
}

export interface DraftEffects {
  schema_version: number;
  modules: number;
  layers: number;
  allowed_dependencies: number;
  rule_ids: string[];
  notes: string[];
}

export type ContractDiffLineKind = 'context' | 'added' | 'removed';

export interface ContractDiffLine {
  kind: ContractDiffLineKind;
  text: string;
  old_line: number | null;
  new_line: number | null;
}

export interface ContractDiff {
  exists: boolean;
  current_text: string;
  changed: boolean;
  lines: ContractDiffLine[];
}

export type SaveAuthorization = 'create' | { replace: { expected_text: string } };

export interface AuditFinding {
  rule_id: string;
  severity: string;
  title: string;
  message: string;
  path: string;
  line_start: number | null;
}

/// Dispensa efetivamente aplicada pelo núcleo, nunca oculta a olho humano.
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

export interface ComplianceReport {
  project: string;
  schema_version: number;
  summary: { findings: number; errors: number; warnings: number; needs_review: number };
  findings: AuditFinding[];
  exceptions_applied: AppliedException[];
  limitations: string[];
}

export interface SaveOutcome {
  saved: { text: string; identity: string; schema_version: number };
  run: {
    mode: string;
    contract: { status: string; schema_version?: number };
    report: ComplianceReport;
  };
  replaced: boolean;
}

export interface ProjectRunStatus {
  mode: string;
  contract: { status: string; schema_version?: number };
}

export type ComponentOrigin = 'declared_package' | 'inferred_directory';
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
export type ComponentConfidence = 'alta' | 'média' | 'baixa' | 'não determinada';

export interface ResponsibilityCandidate {
  path: string;
  candidates: string[];
  confidence: ComponentConfidence;
  confidence_detail: string;
  evidence: string[];
  limitations: string[];
}

export interface EcosystemSignal {
  name: string;
  kind: string;
  evidence: string[];
  limitations: string[];
}

export interface ComponentObservation {
  id: string;
  name: string;
  origin: ComponentOrigin;
  paths: string[];
  files: number;
  ecosystems: string[];
  roles: ComponentRole[];
  role_confidence: ComponentConfidence;
  role_confidence_detail?: string;
  ecosystem_signals?: EcosystemSignal[];
  directory_responsibilities?: ResponsibilityCandidate[];
  evidence: string[];
  limitations: string[];
}

export interface ComponentTopology {
  components: ComponentObservation[];
  limitations: string[];
}

export type IntegrationKind =
  | 'tauri_invoke'
  | 'tauri_command'
  | 'cli_invocation'
  | 'http_route'
  | 'http_call';
export type IntegrationState =
  | 'matched'
  | 'probable'
  | 'external'
  | 'unresolved'
  | 'ambiguous'
  | 'needs_review';

export interface IntegrationObservation {
  component: string;
  kind: IntegrationKind;
  source: string;
  target: string;
  line: number | null;
  evidence: string;
  state: IntegrationState;
  detail: string;
}

export interface DiscoveryCandidates {
  candidate_modules: Array<{
    name: string;
    path: string;
    category: string;
    evidence: string[];
    needs_confirmation: boolean;
  }>;
  observed_dependencies: ObservedDependency[];
  ambiguities: Ambiguity[];
  languages: Array<{ extension: string; files: number; analyzer: string | null }>;
  component_topology?: ComponentTopology;
  integrations?: IntegrationObservation[];
  limitations: string[];
}

export interface DiscoveryReport {
  candidates: DiscoveryCandidates;
  analysis: { limitations: string[] };
}

export interface BuilderStep {
  id: string;
  label: string;
  hint: string;
}

/// Ordem fixa das etapas, usada apenas para apresentação e navegação.
export const BUILDER_STEPS: BuilderStep[] = [
  { id: 'descoberta', label: 'Descoberta', hint: 'O que o programa observou no projeto' },
  { id: 'escopo', label: 'Escopo', hint: 'Quais arquivos entram na análise' },
  { id: 'organizacao', label: 'Organização', hint: 'Como o projeto será dividido' },
  { id: 'modulos', label: 'Módulos', hint: 'As partes do projeto e o que cada uma faz' },
  { id: 'camadas', label: 'Camadas', hint: 'Grupos de módulos e direções permitidas' },
  { id: 'dominios', label: 'Domínios (opcional)', hint: 'Recortes de negócio, quando fizer sentido' },
  { id: 'regras', label: 'Regras', hint: 'Restrições declaradas entre partes' },
  { id: 'excecoes', label: 'Exceções', hint: 'Dispensas justificadas e visíveis' },
  { id: 'dependencias', label: 'Dependências', hint: 'Decisões sobre relações observadas' },
  { id: 'revisao', label: 'Revisão', hint: 'Prévia, efeitos e confirmação' },
];

/// Etapas realmente aplicáveis ao perfil escolhido.
///
/// A estrutura básica não grava camadas, então a etapa correspondente é omitida
/// em vez de exibir uma aba sem conteúdo. O estado do rascunho não muda aqui.
export function stepsForProfile(profile: BuilderProfile): BuilderStep[] {
  return profile === 'modular_monolith'
    ? BUILDER_STEPS.filter((step) => step.id !== 'camadas')
    : BUILDER_STEPS;
}

/// Escolha simples da primeira pergunta; nunca é gravada no contrato.
export type BuilderChoiceId = 'basico' | 'camadas' | 'padrao' | 'nao_sei';

export interface BuilderChoice {
  id: BuilderChoiceId;
  label: string;
  description: string;
  example: string;
  profile: BuilderProfile;
}

/// Opções apresentadas antes de qualquer campo técnico.
///
/// "Não sei" usa o mesmo perfil simples, sem criar um modelo novo no núcleo.
export const BUILDER_CHOICES: BuilderChoice[] = [
  {
    id: 'basico',
    label: 'Quero ver a estrutura básica',
    description: 'Organiza o projeto por partes, sem camadas obrigatórias.',
    example: 'Exemplo: módulos como dominio, aplicacao e infraestrutura.',
    profile: 'modular_monolith',
  },
  {
    id: 'camadas',
    label: 'Quero separar por camadas',
    description: 'Cada parte entra em uma camada e as ligações permitidas são explícitas.',
    example: 'Exemplo: uma camada de interface pode usar a de aplicação.',
    profile: 'layered_monolith',
  },
  {
    id: 'padrao',
    label: 'Quero um padrão com direções definidas',
    description: 'Usa o modelo Clean/Hexagonal com camadas e direções do núcleo.',
    example: 'Exemplo: o centro da aplicação não depende da interface.',
    profile: 'clean_hexagonal',
  },
  {
    id: 'nao_sei',
    label: 'Não sei; quero começar com algo simples',
    description: 'Começa como estrutura básica. Nada impede revisar depois.',
    example: 'Exemplo: só os módulos encontrados, sem camadas.',
    profile: 'modular_monolith',
  },
];

/// Perfil efetivo de cada opção; a interface não cria perfis próprios.
export function profileForChoice(id: BuilderChoiceId): BuilderProfile {
  return BUILDER_CHOICES.find((choice) => choice.id === id)?.profile ?? 'modular_monolith';
}

/// Opção exibida quando o rascunho já traz um perfil definido.
export function choiceForProfile(profile: BuilderProfile): BuilderChoiceId {
  if (profile === 'layered_monolith') {
    return 'camadas';
  }
  if (profile === 'clean_hexagonal') {
    return 'padrao';
  }
  return 'basico';
}

/// Aviso exibido em todas as etapas com sugestões vindas da descoberta.
export const BUILDER_WARNING =
  'As dependências observadas não são aprovadas automaticamente.';

/// Próxima etapa, sem ultrapassar o fim do assistente.
export function nextStep(current: number): number {
  return Math.min(current + 1, BUILDER_STEPS.length - 1);
}

/// Etapa anterior, sem ultrapassar o início do assistente.
export function previousStep(current: number): number {
  return Math.max(current - 1, 0);
}

/// Substitui um módulo mantendo os demais intocados.
export function updateDraftModule(
  current: ContractDraft,
  name: string,
  patch: Partial<DraftModule>,
): ContractDraft {
  return {
    ...current,
    modules: current.modules.map((module) =>
      module.name === name ? { ...module, ...patch } : module,
    ),
  };
}

/// Nome novo determinístico, sem sobrescrever módulos existentes.
function nextModuleName(modules: DraftModule[]): string {
  let index = 1;
  while (modules.some((module) => module.name === `modulo-${index}`)) {
    index += 1;
  }
  return `modulo-${index}`;
}

/// Adiciona um módulo manual, já confirmado porque não vem da descoberta.
export function addDraftModule(current: ContractDraft): ContractDraft {
  const name = nextModuleName(current.modules);
  const layers =
    current.profile === 'layered_monolith' && current.layers.length > 0
      ? current.layers.map((layer, index) =>
          index === 0 ? { ...layer, modules: [...layer.modules, name] } : layer,
        )
      : current.layers;
  return {
    ...current,
    modules: [
      ...current.modules,
      {
        name,
        path: `src/${name}/**`,
        responsibility: 'Responsabilidade a definir',
        allowed_dependencies: [],
        rejected_dependencies: [],
        evidence: [],
        needs_confirmation: false,
      },
    ],
    layers,
  };
}

/// Renomeia um módulo e todas as referências que o núcleo viria a fiscalizar.
export function renameDraftModule(
  current: ContractDraft,
  oldName: string,
  newName: string,
): ContractDraft {
  if (oldName === newName) {
    return current;
  }
  const renamed = (name: string) => (name === oldName ? newName : name);
  return {
    ...current,
    modules: current.modules.map((module) => ({
      ...module,
      name: renamed(module.name),
      allowed_dependencies: module.allowed_dependencies.map(renamed),
      rejected_dependencies: module.rejected_dependencies.map(renamed),
    })),
    layers: current.layers.map((layer) => ({
      ...layer,
      modules: layer.modules.map(renamed),
      allowed_dependencies: layer.allowed_dependencies.map(renamed),
    })),
    domains: current.domains.map((domain) => ({
      ...domain,
      modules: domain.modules.map(renamed),
    })),
    rules: current.rules.map((rule) => ({
      ...rule,
      from: renamed(rule.from),
      to: renamed(rule.to),
    })),
    resolved_ambiguities: current.resolved_ambiguities.map((resolution) => ({
      ...resolution,
      choice: resolution.choice === null ? null : renamed(resolution.choice),
    })),
    pending_decisions: current.pending_decisions.map((decision) => {
      const kind = decision.kind;
      if ('confirm_module' in kind) {
        return {
          ...decision,
          kind: { confirm_module: { name: renamed(kind.confirm_module.name) } },
        };
      }
      if ('resolve_ambiguity' in kind) {
        return {
          ...decision,
          kind: {
            resolve_ambiguity: {
              ...kind.resolve_ambiguity,
              options: kind.resolve_ambiguity.options.map(renamed),
            },
          },
        };
      }
      return {
        ...decision,
        kind: {
          decide_dependency: {
            ...kind.decide_dependency,
            module: renamed(kind.decide_dependency.module),
          },
        },
      };
    }),
  };
}

/// Remove o módulo e limpa referências, decisões e escolhas que ficariam órfãs.
export function removeDraftModule(current: ContractDraft, name: string): ContractDraft {
  const kept = (candidate: string) => candidate !== name;
  return {
    ...current,
    modules: current.modules
      .filter((module) => module.name !== name)
      .map((module) => ({
        ...module,
        allowed_dependencies: module.allowed_dependencies.filter(kept),
        rejected_dependencies: module.rejected_dependencies.filter(kept),
      })),
    layers: current.layers.map((layer) => ({
      ...layer,
      modules: layer.modules.filter(kept),
      allowed_dependencies: layer.allowed_dependencies.filter(kept),
    })),
    domains: current.domains.map((domain) => ({
      ...domain,
      modules: domain.modules.filter(kept),
    })),
    rules: current.rules.filter((rule) => rule.from !== name && rule.to !== name),
    resolved_ambiguities: current.resolved_ambiguities.map((resolution) => ({
      ...resolution,
      choice: resolution.choice === null || resolution.choice === name ? null : resolution.choice,
    })),
    pending_decisions: current.pending_decisions.flatMap((decision) => {
      const kind = decision.kind;
      if ('confirm_module' in kind) {
        return kind.confirm_module.name === name ? [] : [decision];
      }
      if ('resolve_ambiguity' in kind) {
        return [
          {
            ...decision,
            kind: {
              resolve_ambiguity: {
                ...kind.resolve_ambiguity,
                options: kind.resolve_ambiguity.options.filter(kept),
              },
            },
          },
        ];
      }
      return kind.decide_dependency.module === name ? [] : [decision];
    }),
  };
}

/// Renomeia uma camada e as referências de camadas que a apontam como destino.
export function renameDraftLayer(
  current: ContractDraft,
  oldName: string,
  newName: string,
): ContractDraft {
  if (oldName === newName) {
    return current;
  }
  const renamed = (name: string) => (name === oldName ? newName : name);
  return {
    ...current,
    layers: current.layers.map((layer) => ({
      ...layer,
      name: renamed(layer.name),
      allowed_dependencies: layer.allowed_dependencies.map(renamed),
    })),
  };
}

/// Ajusta as camadas ao perfil escolhido, sem avaliar regras arquiteturais.
///
/// `preset` vem do núcleo via Tauri; a interface apenas guarda o que o usuário
/// escolheu e nunca recalcula direções permitidas pelo Clean/Hexagonal.
export function setProfile(
  current: ContractDraft,
  profile: BuilderProfile,
  preset?: DraftLayer[],
): ContractDraft {
  // Presets vazios (monólito em camadas) mantêm a camada inicial de sempre.
  const layers =
    profile === 'modular_monolith'
      ? []
      : preset && preset.length > 0
        ? preset
        : current.layers.length > 0
          ? current.layers
          : [
              {
                name: 'principal',
                modules: current.modules.map((module) => module.name),
                allowed_dependencies: [],
              },
            ];
  return { ...current, profile, layers };
}

/// Nome novo determinístico para uma camada adicional.
function nextLayerName(layers: DraftLayer[]): string {
  let index = 1;
  while (layers.some((layer) => layer.name === `camada-${index}`)) {
    index += 1;
  }
  return `camada-${index}`;
}

/// Adiciona uma camada vazia; a associação de módulos continua explícita.
export function addDraftLayer(current: ContractDraft): ContractDraft {
  return {
    ...current,
    layers: [...current.layers, { name: nextLayerName(current.layers), modules: [], allowed_dependencies: [] }],
  };
}

/// Substitui uma camada mantendo as demais intocadas.
export function updateDraftLayer(
  current: ContractDraft,
  name: string,
  patch: Partial<DraftLayer>,
): ContractDraft {
  return {
    ...current,
    layers: current.layers.map((layer) => (layer.name === name ? { ...layer, ...patch } : layer)),
  };
}

/// Inclui ou remove um módulo de uma camada, sem decidir regras.
export function toggleLayerModule(
  current: ContractDraft,
  layerName: string,
  moduleName: string,
): ContractDraft {
  return {
    ...current,
    layers: current.layers.map((layer) => {
      if (layer.name !== layerName) {
        return layer;
      }
      return {
        ...layer,
        modules: layer.modules.includes(moduleName)
          ? layer.modules.filter((item) => item !== moduleName)
          : [...layer.modules, moduleName],
      };
    }),
  };
}

/// Nome novo determinístico para um domínio adicional.
function nextDomainName(domains: DraftDomain[]): string {
  let index = 1;
  while (domains.some((domain) => domain.name === `dominio-${index}`)) {
    index += 1;
  }
  return `dominio-${index}`;
}

/// Adiciona um domínio vazio; pertencimento e direções são decisões humanas.
export function addDraftDomain(current: ContractDraft): ContractDraft {
  return {
    ...current,
    domains: [
      ...current.domains,
      { name: nextDomainName(current.domains), modules: [], allowed_dependencies: [] },
    ],
  };
}

/// Substitui um domínio mantendo os demais intocados.
export function updateDraftDomain(
  current: ContractDraft,
  name: string,
  patch: Partial<DraftDomain>,
): ContractDraft {
  return {
    ...current,
    domains: current.domains.map((domain) => (domain.name === name ? { ...domain, ...patch } : domain)),
  };
}

/// Remove um domínio e as referências a ele nas regras e exceções.
export function removeDraftDomain(current: ContractDraft, name: string): ContractDraft {
  return {
    ...current,
    domains: current.domains.filter((domain) => domain.name !== name),
    rules: current.rules.filter((rule) => rule.from !== name && rule.to !== name),
    exceptions: current.exceptions.filter(
      (exception) => exception.from !== name && exception.to !== name,
    ),
  };
}

/// Identificador novo determinístico para uma regra adicional.
function nextRuleName(rules: DraftRule[]): string {
  let index = 1;
  while (rules.some((rule) => rule.id === `regra-${index}`)) {
    index += 1;
  }
  return `regra-${index}`;
}

/// Adiciona uma regra declarativa com campos obrigatórios em branco.
export function addDraftRule(current: ContractDraft): ContractDraft {
  return {
    ...current,
    rules: [
      ...current.rules,
      {
        id: nextRuleName(current.rules),
        scope: 'module',
        from: '',
        to: '',
        severity: 'needs_review',
        justification: '',
      },
    ],
  };
}

/// Substitui uma regra mantendo as demais intocadas.
export function updateDraftRule(
  current: ContractDraft,
  id: string,
  patch: Partial<DraftRule>,
): ContractDraft {
  return {
    ...current,
    rules: current.rules.map((rule) => (rule.id === id ? { ...rule, ...patch } : rule)),
  };
}

/// Remove uma regra e as exceções que a dispensavam.
export function removeDraftRule(current: ContractDraft, id: string): ContractDraft {
  return {
    ...current,
    rules: current.rules.filter((rule) => rule.id !== id),
    exceptions: current.exceptions.filter((exception) => exception.rule !== id),
  };
}

/// Adiciona uma exceção com justificativa obrigatória em branco.
export function addDraftException(current: ContractDraft): ContractDraft {
  return {
    ...current,
    exceptions: [
      ...current.exceptions,
      { rule: '', from: '', to: '', justification: '' },
    ],
  };
}

/// Substitui uma exceção pelo índice, mantendo as demais intocadas.
export function updateDraftException(
  current: ContractDraft,
  index: number,
  patch: Partial<DraftException>,
): ContractDraft {
  return {
    ...current,
    exceptions: current.exceptions.map((exception, position) =>
      position === index ? { ...exception, ...patch } : exception,
    ),
  };
}

/// Remove uma exceção pelo índice.
export function removeDraftException(current: ContractDraft, index: number): ContractDraft {
  return {
    ...current,
    exceptions: current.exceptions.filter((_, position) => position !== index),
  };
}

/// Registra a decisão humana sobre uma relação observada.
export function decideDependency(
  current: ContractDraft,
  moduleName: string,
  target: string,
  allow: boolean,
): ContractDraft {
  return updateDraftModule(current, moduleName, {
    allowed_dependencies: allow
      ? [...new Set([...currentModule(current, moduleName).allowed_dependencies, target])]
      : currentModule(current, moduleName).allowed_dependencies.filter((item) => item !== target),
    rejected_dependencies: allow
      ? currentModule(current, moduleName).rejected_dependencies.filter((item) => item !== target)
      : [...new Set([...currentModule(current, moduleName).rejected_dependencies, target])],
  });
}

/// Módulo atual, usado apenas para calcular a próxima lista de escolhas.
function currentModule(current: ContractDraft, name: string): DraftModule {
  return (
    current.modules.find((module) => module.name === name) ?? {
      name,
      path: '',
      responsibility: '',
      allowed_dependencies: [],
      rejected_dependencies: [],
      evidence: [],
      needs_confirmation: true,
    }
  );
}

/// Cria ou substitui a escolha de uma ambiguidade com o mesmo par assunto/detalhe.
export function setResolution(
  current: ContractDraft,
  subject: string,
  detail: string,
  choice: string | null,
): ContractDraft {
  const entry: AmbiguityResolution = { subject, detail, choice };
  const exists = current.resolved_ambiguities.some(
    (resolution) => resolution.subject === subject && resolution.detail === detail,
  );
  return {
    ...current,
    resolved_ambiguities: exists
      ? current.resolved_ambiguities.map((resolution) =>
          resolution.subject === subject && resolution.detail === detail ? entry : resolution,
        )
      : [...current.resolved_ambiguities, entry],
  };
}

/// Ambiguidade de origem, no formato serializado pelo núcleo.
type ResolutionKind = {
  subject: string;
  detail: string;
  options: string[];
};

function decisionResolution(kind: PendingDecisionKind): ResolutionKind | null {
  return 'resolve_ambiguity' in kind ? kind.resolve_ambiguity : null;
}

function decidedDependency(
  kind: PendingDecisionKind,
): { source: string; target: string; module: string } | null {
  return 'decide_dependency' in kind ? kind.decide_dependency : null;
}

/// Traduz as decisões do núcleo em itens editáveis, sem recomputar correspondências.
export function observedDecisionItems(current: ContractDraft): ObservedDecisionItem[] {
  const direct = new Map<string, string>();
  const sourceAmbiguities = new Map<string, ResolutionKind>();
  for (const decision of current.pending_decisions) {
    const dependency = decidedDependency(decision.kind);
    if (dependency) {
      direct.set(`${dependency.source}->${dependency.target}`, dependency.module);
    }
    const resolution = decisionResolution(decision.kind);
    if (resolution?.subject.startsWith('origem da relação:')) {
      sourceAmbiguities.set(resolution.subject, resolution);
    }
  }

  return current.observed_dependencies.map((dependency) => {
    const moduleName = direct.get(`${dependency.source}->${dependency.target}`) ?? null;
    // O assunto é o identificador estável usado pelo núcleo para esta relação.
    const ambiguity =
      moduleName === null
        ? sourceAmbiguities.get(
            `origem da relação: ${dependency.source} -> ${dependency.target}`,
          ) ?? null
        : null;
    const selected =
      current.resolved_ambiguities.find(
        (resolution) =>
          resolution.subject === ambiguity?.subject && resolution.detail === ambiguity?.detail,
      )?.choice ?? null;

    return {
      source: dependency.source,
      target: dependency.target,
      detail: dependency.detail,
      resolution: dependency.resolution,
      line: dependency.line,
      evidence: dependency.evidence,
      moduleName,
      ambiguitySubject: ambiguity?.subject ?? null,
      ambiguityDetail: ambiguity?.detail ?? null,
      options: ambiguity?.options ?? [],
      selected,
    };
  });
}

/// Registra permitir/rejeitar e, quando necessário, a origem da relação.

export type DependencyDecisionState = 'pending' | 'allowed' | 'rejected';

/// Filtro de estado para a lista de dependências observadas.
export type DependencyDecisionFilter = 'all' | 'pending' | 'allowed' | 'rejected';

/// Conta decisões por estado para um conjunto de itens.
export function dependencyDecisionCounts(
  current: ContractDraft,
  items: ObservedDecisionItem[],
): { total: number; pending: number; allowed: number; rejected: number } {
  let pending = 0;
  let allowed = 0;
  let rejected = 0;
  for (const item of items) {
    const state = dependencyDecisionState(current, item, item.selected ?? item.moduleName ?? '');
    if (state === 'allowed') allowed += 1;
    else if (state === 'rejected') rejected += 1;
    else pending += 1;
  }
  return { total: items.length, pending, allowed, rejected };
}

/// Filtra relações por texto e por estado da decisão.
export function filterObservedDependencyItems(
  current: ContractDraft,
  items: ObservedDecisionItem[],
  query: string,
  state: DependencyDecisionFilter,
): ObservedDecisionItem[] {
  const q = query.trim().toLowerCase();
  return items.filter((item) => {
    const selected = item.selected ?? item.moduleName ?? '';
    const decision = dependencyDecisionState(current, item, selected);
    if (state !== 'all' && decision !== state) return false;
    if (!q) return true;
    const haystack = [
      item.source,
      item.target,
      item.detail,
      item.moduleName ?? '',
      item.selected ?? '',
      item.resolution,
      dependencyDecisionLabel(decision),
    ]
      .join(' ')
      .toLowerCase();
    return haystack.includes(q);
  });
}

export interface ObservedDependencyGroup {
  key: string;
  label: string;
  items: ObservedDecisionItem[];
  counts: { total: number; pending: number; allowed: number; rejected: number };
}

/// Agrupa relações por módulo de origem (ou ambiguidade) para reduzir rolagem.
export function groupObservedDependencyItems(
  current: ContractDraft,
  items: ObservedDecisionItem[],
): ObservedDependencyGroup[] {
  const groups = new Map<string, ObservedDependencyGroup>();
  for (const item of items) {
    const key = item.moduleName ?? item.ambiguitySubject ?? `source:${item.source}`;
    const label = item.moduleName
      ? `Módulo de origem: ${item.moduleName}`
      : item.ambiguitySubject
        ? `Origem ambígua: ${item.ambiguitySubject}`
        : `Origem: ${item.source}`;
    const group = groups.get(key) ?? {
      key,
      label,
      items: [],
      counts: { total: 0, pending: 0, allowed: 0, rejected: 0 },
    };
    group.items.push(item);
    const state = dependencyDecisionState(current, item, item.selected ?? item.moduleName ?? '');
    group.counts.total += 1;
    group.counts[state] += 1;
    groups.set(key, group);
  }
  return [...groups.values()].sort((a, b) => {
    if (a.counts.pending !== b.counts.pending) return b.counts.pending - a.counts.pending;
    return a.label.localeCompare(b.label, 'pt-BR');
  });
}

/// Estado atual da decisão para uma relação observada, calculado a partir do rascunho.
export function dependencyDecisionState(
  current: ContractDraft,
  item: ObservedDecisionItem,
  moduleName: string,
): DependencyDecisionState {
  if (!moduleName) {
    return 'pending';
  }
  const module = current.modules.find((candidate) => candidate.name === moduleName);
  if (!module) {
    return 'pending';
  }
  if (module.allowed_dependencies.includes(item.target)) {
    return 'allowed';
  }
  if (module.rejected_dependencies.includes(item.target)) {
    return 'rejected';
  }
  return 'pending';
}

export function dependencyDecisionLabel(state: DependencyDecisionState): string {
  if (state === 'allowed') {
    return 'permitida';
  }
  if (state === 'rejected') {
    return 'rejeitada';
  }
  return 'pendente';
}

/// Registra permitir/rejeitar e, quando necessário, a origem da relação.
export function decideObservedDependency(
  current: ContractDraft,
  item: ObservedDecisionItem,
  moduleName: string,
  allow: boolean,
): ContractDraft {
  const decided = decideDependency(current, moduleName, item.target, allow);
  return item.ambiguitySubject === null
    ? decided
    : setResolution(decided, item.ambiguitySubject, item.ambiguityDetail ?? '', moduleName);
}

/// Rótulo curto do modo devolvido pelo núcleo, sem o prefixo de status.
export function runModeLabel(run: ProjectRunStatus): string {
  if (run.mode === 'checkup') {
    return 'check-up rápido (sem usar contrato)';
  }
  if (run.contract.status === 'present') {
    return `conformidade (contrato v${run.contract.schema_version ?? '?'})`;
  }
  return 'descoberta (sem contrato)';
}

/// Modo devolvido pelo núcleo, em texto legível.
export function detectedStatus(run: ProjectRunStatus): string {
  return `Modo: ${runModeLabel(run)}`;
}

export interface ValidationIssueLink {
  step: BuilderStep['id'];
  label: string;
  text: string;
}

function labelForIssue(issue: Pick<ValidationIssue, 'step' | 'code' | 'subject' | 'message'>): string {
  if (issue.code === 'builder.module_not_confirmed' && issue.subject) return `Abrir módulo ${issue.subject}`;
  if (issue.step === 'dependencias') return issue.code === 'builder.ambiguity_unresolved' ? 'Abrir ambiguidades/dependências' : 'Abrir dependências';
  if (issue.step === 'camadas') return 'Abrir camadas';
  if (issue.step === 'dominios') return 'Abrir domínios';
  if (issue.step === 'excecoes') return 'Abrir exceções';
  if (issue.step === 'regras') return 'Abrir regras';
  if (issue.step === 'modulos') return 'Abrir módulos/escopo';
  return 'Ver detalhes';
}

/// Localiza a etapa mais provável para um erro de validação.
/// Prefere metadados estruturados do núcleo e usa regex apenas como fallback.
export function validationIssueLink(message: string, issue?: ValidationIssue): ValidationIssueLink | null {
  if (issue) {
    return { step: issue.step, label: labelForIssue(issue), text: issue.message || message };
  }
  const moduleMatch = message.match(/m[oó]dulo ainda n[ãa]o confirmado:\s*(.+)$/i);
  if (moduleMatch) {
    return { step: 'modulos', label: `Abrir módulo ${moduleMatch[1]}`, text: message };
  }
  if (/depend[êe]ncia observada sem decis[ãa]o|rela[çc][ãa]o observada sem decis[ãa]o|origem da rela[çc][ãa]o/i.test(message)) {
    return { step: 'dependencias', label: 'Abrir dependências', text: message };
  }
  if (/ambiguidade n[ãa]o resolvida|escolha .* n[ãa]o est[áa] entre as op[çc][õo]es/i.test(message)) {
    return { step: 'dependencias', label: 'Abrir ambiguidades/dependências', text: message };
  }
  if (/camada|perfil .* camada|perfil em camadas/i.test(message)) {
    return { step: 'camadas', label: 'Abrir camadas', text: message };
  }
  if (/dom[íi]nio/i.test(message)) {
    return { step: 'dominios', label: 'Abrir domínios', text: message };
  }
  if (/exce[çc][ãa]o/i.test(message)) {
    return { step: 'excecoes', label: 'Abrir exceções', text: message };
  }
  if (/regra/i.test(message)) {
    return { step: 'regras', label: 'Abrir regras', text: message };
  }
  if (/m[oó]dulo|path|nome do projeto|raiz do projeto|include|exclude/i.test(message)) {
    return { step: 'modulos', label: 'Abrir módulos/escopo', text: message };
  }
  return { step: 'revisao', label: 'Ver detalhes', text: message };
}

/// Resultado da validação feita pelo núcleo, sem interpretá-lo.
export function validationMessage(result: ValidationResult): string {
  return result.valid
    ? `Rascunho válido${result.identity ? ` (identidade ${result.identity})` : ''}`
    : `Rascunho inválido: ${result.errors.join('; ')}`;
}

/// Contagens e regras devolvidas pelo núcleo para a tela de revisão.
export function effectsLine(effects: DraftEffects): string {
  return `${effects.modules} módulos · ${effects.layers} camadas · ${effects.allowed_dependencies} dependências permitidas · regras: ${effects.rule_ids.join(', ')}`;
}

/// Evidência longa é resumida sem alterar o texto recebido quando é curta.
export function evidenceLine(evidence: string): string {
  return evidence.length > 120 ? `${evidence.slice(0, 120)}...` : evidence;
}

/// Aviso curto exibido junto às sugestões.
export function warningText(): string {
  return BUILDER_WARNING;
}

/// Símbolo textual de cada linha do diff; nenhum texto é alterado.
export function diffLinePrefix(kind: ContractDiffLineKind): string {
  if (kind === 'added') {
    return '+';
  }
  if (kind === 'removed') {
    return '-';
  }
  return ' ';
}

/// Resumo das contagens devolvidas pelo núcleo.
export function diffSummary(diff: ContractDiff): string {
  if (!diff.changed) {
    return 'Contrato inalterado';
  }
  const added = diff.lines.filter((line) => line.kind === 'added').length;
  const removed = diff.lines.filter((line) => line.kind === 'removed').length;
  return `${added} ${added === 1 ? 'linha adicionada' : 'linhas adicionadas'} · ${removed} ${removed === 1 ? 'linha removida' : 'linhas removidas'}`;
}

/// Autorização enviada ao núcleo, com o texto conferido no painel de diff.
export function saveAuthorization(diff: ContractDiff): SaveAuthorization {
  return diff.exists
    ? { replace: { expected_text: diff.current_text } }
    : 'create';
}

/// Texto da confirmação final, distinto para criação e substituição.
export function saveConfirmationText(diff: ContractDiff): string {
  return diff.exists
    ? 'Substituir auditor.toml com o texto revisado'
    : 'Criar auditor.toml com o texto revisado';
}

/// Observações da descoberta, exibidas sem classificação de conformidade.
export function observationLines(report: DiscoveryReport | null, limit = 8): string[] {
  if (report === null) {
    return [];
  }
  const dependencies = report.candidates.observed_dependencies
    .slice(0, limit)
    .map((dependency) =>
      `${dependency.source} → ${dependency.target} [${dependency.resolution}]`,
    );
  return [...dependencies, ...report.candidates.limitations];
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

const INTEGRATION_KIND_LABELS: Record<IntegrationKind, string> = {
  tauri_invoke: 'chamada do frontend desktop para o backend desktop',
  tauri_command: 'comando registrado no backend desktop',
  cli_invocation: 'extensão chamando o programa de linha de comando (CLI)',
  http_route: 'rota HTTP no servidor',
  http_call: 'chamada HTTP do cliente/interface',
};

const INTEGRATION_STATE_LABELS: Record<IntegrationState, string> = {
  matched: 'confirmada localmente',
  probable: 'provável, mas ainda precisa de revisão',
  external: 'aponta para endereço externo',
  unresolved: 'não confirmada localmente',
  ambiguous: 'ambígua (mais de uma possibilidade)',
  needs_review: 'precisa de revisão',
};

/// Resumo simples do tipo provável de projeto, sem afirmar como fato confirmado.
export function discoveryProjectKind(report: DiscoveryReport): string {
  const components = report.candidates.component_topology?.components ?? [];
  if (components.length === 0) {
    return 'Não foi possível identificar partes principais com confiança suficiente.';
  }
  const roles = new Set(components.flatMap((component) => component.roles));
  const origins = new Set(components.map((component) => component.origin));
  const hasFrontend = roles.has('frontend');
  const hasBackend = roles.has('backend') || roles.has('api');
  const hasFullStack = roles.has('full_stack');
  const hasDesktop = roles.has('desktop_app');
  const hasCli = roles.has('cli');
  const hasOnlyUnknown = roles.size === 1 && roles.has('unknown');

  let kind = 'Parece ser um projeto de software com partes identificadas.';
  if (hasFrontend && hasBackend) {
    kind = 'Parece ser um projeto com interface e servidor/API em partes separadas.';
  } else if (hasFullStack) {
    kind = 'Parece ser um projeto com interface e servidor no mesmo pacote (full-stack).';
  } else if (hasFrontend) {
    kind = 'Parece ser um projeto com interface (frontend).';
  } else if (hasBackend) {
    kind = 'Parece ser um projeto com servidor/API (backend).';
  } else if (hasDesktop) {
    kind = 'Parece ser uma aplicação desktop.';
  } else if (hasCli) {
    kind = 'Parece ser um programa de linha de comando (CLI).';
  } else if (hasOnlyUnknown) {
    kind = 'Foram encontradas partes do projeto, mas o papel delas ainda não está claro.';
  }

  if (origins.has('inferred_directory')) {
    return `${kind} Algumas partes são hipóteses e precisam de revisão.`;
  }
  return kind;
}

/// Linhas legíveis para componentes encontrados/sugeridos.
export function discoveryComponentLines(report: DiscoveryReport, limit = 8): string[] {
  const components = report.candidates.component_topology?.components ?? [];
  return components.slice(0, limit).map((component) => {
    const roleText =
      component.roles.length === 0
        ? ROLE_LABELS.unknown
        : component.roles.map((role) => ROLE_LABELS[role]).join(', ');
    const paths = component.paths.length > 0 ? component.paths.join(', ') : 'raiz';
    return `${component.name} (${paths}) — ${roleText}; ${CONFIDENCE_LABELS[component.role_confidence]}; ${ORIGIN_LABELS[component.origin]}.`;
  });
}

/// Resumo de conexões observadas, sem apresentar hipótese como fato confirmado.
export function discoveryConnectionLines(report: DiscoveryReport, limit = 8): string[] {
  const integrations = report.candidates.integrations ?? [];
  return integrations.slice(0, limit).map((integration) => {
    const where = integration.line ? `${integration.source}:${integration.line}` : integration.source;
    return `${INTEGRATION_KIND_LABELS[integration.kind]}: ${integration.target} — ${INTEGRATION_STATE_LABELS[integration.state]}. Evidência: ${where}. ${integration.detail}`;
  });
}

/// Separa observações confirmadas de hipóteses/pontos de revisão.
export function discoveryStatusGroups(report: DiscoveryReport): {
  confirmed: string[];
  hypotheses: string[];
} {
  const components = report.candidates.component_topology?.components ?? [];
  const integrations = report.candidates.integrations ?? [];
  const confirmed: string[] = [];
  const hypotheses: string[] = [];

  for (const component of components) {
    const line = `${component.name}: ${ORIGIN_LABELS[component.origin]}; papel ${CONFIDENCE_LABELS[component.role_confidence]}.`;
    if (component.origin === 'declared_package' && component.role_confidence === 'alta') {
      confirmed.push(line);
    } else {
      hypotheses.push(line);
    }
  }

  for (const integration of integrations) {
    const line = `${integration.target} (${INTEGRATION_KIND_LABELS[integration.kind]}): ${INTEGRATION_STATE_LABELS[integration.state]}.`;
    if (integration.state === 'matched' || integration.state === 'external') {
      confirmed.push(line);
    } else {
      hypotheses.push(line);
    }
  }

  for (const ambiguity of report.candidates.ambiguities ?? []) {
    hypotheses.push(`Ambiguidade: ${ambiguity.subject} — ${ambiguity.detail}`);
  }

  return { confirmed, hypotheses };
}

/// Achados da auditoria de conformidade executada após a gravação.
export function complianceLines(outcome: SaveOutcome, limit = 8): string[] {
  return outcome.run.report.findings
    .slice(0, limit)
    .map((finding) => `${finding.rule_id}: ${finding.message} (${finding.path})`);
}

/// Dispensas aplicadas, exibidas explicitamente junto dos achados.
export function exceptionLines(outcome: SaveOutcome, limit = 8): string[] {
  return (outcome.run.report.exceptions_applied ?? [])
    .slice(0, limit)
    .map((exception) =>
      `exceção aplicada: ${exception.rule} ${exception.from} → ${exception.to} — ${exception.justification}`,
    );
}

/// Linha de identidade do contrato gravado e do modo da auditoria posterior.
export function savedOutcomeLine(outcome: SaveOutcome): string {
  const version = outcome.run.contract.schema_version ?? outcome.saved.schema_version;
  const mode = outcome.run.mode === 'compliance' ? 'conformidade' : outcome.run.mode;
  return `Contrato aprovado v${version} · identidade ${outcome.saved.identity} · modo ${mode}`;
}
