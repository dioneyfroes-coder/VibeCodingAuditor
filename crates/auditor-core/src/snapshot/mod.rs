//! Modelo versionado e determinístico de snapshot estrutural (Etapa 12, fase 12.1).
//!
//! O snapshot separa três camadas que nunca se misturam:
//!
//! 1. `content`: arquitetura observada e cobertura estrutural — única parte que
//!    entra em `content_hash` (SHA-256 hexadecimal de `serde_json::to_vec(&content)`).
//! 2. Metadados de captura (`captured_at`, `provenance`, `limitations`, `engine`,
//!    `project`): identificam quando/como a captura ocorreu, sem alterar o hash do
//!    conteúdo estrutural. `project` e `engine` participam de compatibilidade, não
//!    de `content_hash`.
//! 3. Envelope versionado (`schema_version` e `content_hash`): controlam formato e
//!    integridade do payload.
//!
//! Regras gerais:
//! - nenhum campo de `content` é omitido na serialização (`None` vira `null`),
//!   evitando ambiguidade de forma no hash;
//! - toda struct e enum deste módulo rejeita campos desconhecidos no JSON;
//! - `from_json` verifica `schema_version` antes do parse tipado, valida todas as
//!   invariantes estruturais e reconfere `content_hash`;
//! - nada aqui lê Git, SQLite, relógio, IA ou modifica `auditor.toml`/`AuditReport`;
//! - snapshot não aprova arquitetura: papéis, responsabilidades, candidatos e
//!   padrões permanecem hipóteses (`epistemic_status` distingue `observed`,
//!   `probable` e `unknown`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

mod build;
mod sanitize;

pub use sanitize::{PathKind, normalize_path, validate_path};

use sanitize::{normalize_path_for, validate_path_for};

/// Versão atual do schema serializado de `StructuralSnapshot`.
pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;

/// Marcador fixo para alvo de `invoke` cuja expressão é dinâmica.
pub const DYNAMIC_EXPRESSION_PLACEHOLDER: &str = "<expressão dinâmica>";

/// Marcador fixo para URL de `HttpCall` cuja URL é dinâmica.
pub const DYNAMIC_URL_PLACEHOLDER: &str = "<URL dinâmica>";

/// Erro explícito produzido por construção, validação, serialização ou leitura de snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotError {
    /// Texto de entrada não é JSON sintaticamente válido ou não é um objeto.
    InvalidFormat {
        /// Explicação do erro de sintaxe/formato.
        message: String,
    },
    /// `schema_version` numérico difere da versão suportada pelo motor.
    UnsupportedSchemaVersion {
        /// Versão encontrada no JSON ou no valor validado.
        found: u64,
        /// Versão suportada (`SNAPSHOT_SCHEMA_VERSION`).
        supported: u32,
    },
    /// JSON válido viola o schema tipado (campo desconhecido, ausente, tipo ou enum inválido).
    UnknownOrInvalidField {
        /// Mensagem detalhada do desserializador.
        message: String,
    },
    /// Campo conhecido viola uma invariante semântica ou de canonicalização.
    InvalidField {
        /// Caminho lógico do campo (por exemplo `content.components[0].paths`).
        field: String,
        /// Motivo da rejeição.
        reason: String,
    },
    /// Object ID Git não é hex minúsculo de 40 (SHA-1) ou 64 (SHA-256) caracteres.
    InvalidOid {
        /// Campo da proveniência que contém o OID.
        field: String,
        /// Valor rejeitado.
        value: String,
    },
    /// Combinação de campos de proveniência Git incoerente.
    InvalidProvenance {
        /// Motivo da incoerência.
        reason: String,
    },
    /// Referência cruzada interna aponta para identificador/caminho inexistente.
    DanglingReference {
        /// Campo que contém a referência (`components[].parent`, `file_dependencies[].resolved_path`, etc.).
        field: String,
        /// Identificador referenciado e não encontrado.
        id: String,
    },
    /// Modo de execução não gera snapshot arquitetural (`checkup`).
    UnsupportedMode {
        /// Nome estável do modo rejeitado.
        mode: String,
    },
    /// `content_hash` declarado não corresponde ao hash recomputado de `content`.
    ContentHashMismatch {
        /// Hash recomputado a partir de `content`.
        computed: String,
        /// Hash declarado no campo `content_hash`.
        declared: String,
    },
    /// Dois snapshots têm bloqueios que impedem comparação automática.
    IncompatibleSnapshots {
        /// Lista determinística dos motivos de bloqueio.
        reasons: Vec<String>,
    },
    /// Falha ao serializar `content` ou o snapshot completo.
    Serialization {
        /// Mensagem do serializador.
        message: String,
    },
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat { message } => {
                write!(formatter, "formato inválido de snapshot: {message}")
            }
            Self::UnsupportedSchemaVersion { found, supported } => write!(
                formatter,
                "versão de schema de snapshot não suportada: encontrada {found}, suportada {supported}"
            ),
            Self::UnknownOrInvalidField { message } => {
                write!(
                    formatter,
                    "campo desconhecido ou valor inválido no snapshot: {message}"
                )
            }
            Self::InvalidField { field, reason } => {
                write!(formatter, "campo `{field}` inválido no snapshot: {reason}")
            }
            Self::InvalidOid { field, value } => write!(
                formatter,
                "OID Git inválido em `{field}` (`{value}`): esperado hex minúsculo de 40 ou 64 caracteres"
            ),
            Self::InvalidProvenance { reason } => {
                write!(formatter, "proveniência Git inválida no snapshot: {reason}")
            }
            Self::DanglingReference { field, id } => write!(
                formatter,
                "referência não encontrada no snapshot: `{field}` aponta para `{id}`"
            ),
            Self::UnsupportedMode { mode } => write!(
                formatter,
                "modo `{mode}` não produz snapshot estrutural na 12.1 (use discovery ou compliance)"
            ),
            Self::ContentHashMismatch { computed, declared } => write!(
                formatter,
                "content_hash divergente: recomputado {computed}, declarado {declared}"
            ),
            Self::IncompatibleSnapshots { reasons } => write!(
                formatter,
                "snapshots incompatíveis para comparação automática: {}",
                reasons.join("; ")
            ),
            Self::Serialization { message } => {
                write!(formatter, "falha ao serializar snapshot: {message}")
            }
        }
    }
}

impl std::error::Error for SnapshotError {}

/// Motor que produziu o snapshot (fora de `content_hash`; entra na compatibilidade).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotEngine {
    /// Nome do núcleo (`auditor-core`).
    pub name: String,
    /// Versão exata do pacote do núcleo no momento da captura.
    pub version: String,
}

/// Identidade lógica do projeto e raiz relativa (fora de `content_hash`; entra na compatibilidade).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotProject {
    /// Identificador derivado deterministicamente de `name` e `root` (`project:` + 32 hex).
    pub id: String,
    /// Nome lógico do projeto (nunca caminho absoluto).
    pub name: String,
    /// Rótulo relativo da raiz analisada (`PathKind::Directory`, `"."` por padrão).
    pub root: String,
}

/// Estado de um working tree capturado no momento do snapshot.
///
/// A variante `Clean` não possui listas; a variante `Dirty` exige ao menos uma
/// lista não vazia, tornando impossível descrever estado sujo como limpo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkingTreeState {
    /// Nenhuma alteração staged, unstaged ou untracked em relação à base.
    Clean,
    /// Working tree com alterações ainda não commitadas.
    Dirty {
        /// Caminhos relativos com alterações em stage (ordenados, sem duplicatas).
        staged_paths: Vec<String>,
        /// Caminhos relativos com alterações fora de stage (ordenados, sem duplicatas).
        unstaged_paths: Vec<String>,
        /// Caminhos relativos não rastreados (ordenados, sem duplicatas).
        untracked_paths: Vec<String>,
    },
}

/// Proveniência Git opcional, fornecida como dado (a 12.1 não lê Git).
///
/// OIDs são normalizados para hex minúsculo pelos construtores do snapshot.
/// `parent_oids` preserva a ordem declarada (o primeiro pai de um merge importa).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SnapshotProvenance {
    /// Snapshot de um commit imutável. O `content` deve descrever exatamente a árvore
    /// desse commit; nunca usar esta variante para árvore com alterações não commitadas.
    Commit {
        /// OID do commit analisado.
        commit_oid: String,
        /// OID da árvore (`tree`) exatamente analisada.
        tree_oid: String,
        /// OIDs dos pais na ordem original do commit (vazio em commit raiz).
        parent_oids: Vec<String>,
        /// Referência/branch local conhecida na captura, quando houver.
        local_ref: Option<String>,
    },
    /// Snapshot do working tree atual, baseado (ou não) em um commit HEAD.
    WorkingTree {
        /// OID do commit base (HEAD) quando existe; `None` em repositório sem commit.
        base_commit_oid: Option<String>,
        /// OID da árvore do commit base, quando conhecido.
        base_tree_oid: Option<String>,
        /// Referência/branch local atual, quando conhecida.
        local_ref: Option<String>,
        /// Indicação inequívoca de limpo ou sujo, com listas separadas.
        state: WorkingTreeState,
    },
}

/// Opções explícitas de captura de snapshot (sem I/O e sem relógio interno).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SnapshotOptions {
    /// Nome lógico do projeto; quando `None`, usa o último segmento de `inventory.root`.
    pub project_name: Option<String>,
    /// Rótulo relativo da raiz (`PathKind::Directory`); padrão `"."`.
    pub root_label: Option<String>,
    /// Data/hora ISO-8601 fornecida pelo chamador, apenas como metadado (fora do hash).
    pub captured_at: Option<String>,
    /// Proveniência Git fornecida pelo chamador (fora do hash).
    pub provenance: Option<SnapshotProvenance>,
    /// Ressalvas adicionais do chamador, sanitizadas, ordenadas e fora do hash.
    pub extra_limitations: Vec<String>,
}

/// Modo estrutural representado no snapshot (`checkup` não gera snapshot).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotMode {
    /// Descoberta estrutural sem regras de contrato aplicadas como conformidade.
    Discovery,
    /// Análise em modo conformidade com contrato.
    Compliance,
}

/// Estado do contrato no conteúdo arquitetural (participa de `content_hash`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum SnapshotContractStatus {
    /// Ausência de contrato.
    Missing,
    /// Contrato presente e válido, com sua versão de schema.
    Present {
        /// Versão do schema do contrato lido.
        schema_version: u32,
    },
}

/// Nível epistêmico de uma afirmação observada no snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpistemicStatus {
    /// Fato sintático/estrutural diretamente observado no subconjunto analisado.
    Observed,
    /// Hipótese ou sugestão sustentada por sinais, sem confirmação final.
    Probable,
    /// Evidência insuficiente, ambiguidade ou extração dinâmica sem conclusão.
    Unknown,
}

/// Origem de um componente reconhecido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotComponentOrigin {
    /// Limite sustentado por manifesto declarado.
    DeclaredPackage,
    /// Agrupamento heurístico por diretório, sem manifesto.
    InferredDirectory,
}

/// Papel funcional sugerido para um componente (hipótese, nunca aprovação).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotRole {
    /// Interface web.
    Frontend,
    /// Servidor ou serviço.
    Backend,
    /// API observada.
    Api,
    /// Interface e servidor no mesmo pacote.
    FullStack,
    /// Biblioteca reutilizável.
    Library,
    /// Executável de linha de comando.
    Cli,
    /// Aplicação desktop.
    DesktopApp,
    /// Processo de trabalho assíncrono.
    Worker,
    /// Código compartilhado.
    Shared,
    /// Sem evidência suficiente para sugerir papel.
    Unknown,
}

/// Confiança qualitativa tipada (substitui strings PT de `ComponentConfidence`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotConfidence {
    /// Confiança alta.
    High,
    /// Confiança média.
    Medium,
    /// Confiança baixa.
    Low,
    /// Confiança não determinada.
    Undetermined,
}

/// Extensão inventariada e analisador determinístico disponível.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotLanguage {
    /// Extensão normalizada como em `inventory.files[].extension` (sem ponto).
    pub extension: String,
    /// Quantidade de arquivos inventariados com essa extensão.
    pub files: usize,
    /// Nome do analisador (`rust`, `typescript_javascript`, `python`) ou `None`.
    pub analyzer: Option<String>,
}

/// Tipo de sinal de ecossistema reconhecido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotSignalKind {
    /// Framework de aplicação.
    Framework,
    /// Biblioteca declarada.
    Library,
    /// Ferramenta de build ou configuração.
    BuildTool,
    /// Runtime declarado.
    Runtime,
    /// Configuração nomeada.
    Configuration,
    /// Metadado de manifesto (`bin`, `main`, `exports`).
    PackageMetadata,
}

/// Origem verificável de um sinal de ecossistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotSignalOrigin {
    /// Dependência declarada em manifesto.
    DeclaredDependency,
    /// Arquivo de configuração nomeado.
    Configuration,
    /// Trecho encontrado em arquivo do inventário.
    Source,
    /// Metadado lido de manifesto sem execução.
    PackageMetadata,
}

/// Sinal de ecossistema sem `evidence` bruta nem prosa local volátil.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotEcosystemSignal {
    /// Nome normalizado do sinal (`react`, `fastify`, etc.).
    pub name: String,
    /// Tipo do sinal.
    pub kind: SnapshotSignalKind,
    /// Origens ordenadas e sem duplicatas.
    pub origins: Vec<SnapshotSignalOrigin>,
}

/// Pacote declarado associado a um componente (sem `evidence` de linha).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotDeclaredPackage {
    /// Nome declarado no manifesto.
    pub name: String,
    /// Ecossistema do manifesto (`cargo`, `npm`, etc.).
    pub ecosystem: String,
    /// Caminho do manifesto (`File`).
    pub manifest_path: String,
    /// Diretório do pacote (`Directory`).
    pub source_path: String,
}

/// Evidência tipada de papel, sem `detail` nem `evidence` prosaicos.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotRoleEvidence {
    /// Papel sugerido.
    pub role: SnapshotRole,
    /// Confiança individual naquele papel.
    pub confidence: SnapshotConfidence,
    /// Grau epistêmico da sugestão de papel.
    pub epistemic_status: EpistemicStatus,
}

/// Responsabilidade provável de diretório com confiança tipada.
///
/// `candidates` preserva o vocabulário canônico em português de
/// `responsibilities.rs` (`domínio`, `aplicação`, `funcionalidades`, `modelos`,
/// `tipos`, `infraestrutura`, `apresentação`, `backend`, `compartilhado`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotDirectoryResponsibility {
    /// Diretório relativo (`Directory`).
    pub path: String,
    /// Responsabilidades candidatas, ordenadas e sem duplicatas.
    pub candidates: Vec<String>,
    /// Confiança qualitativa.
    pub confidence: SnapshotConfidence,
    /// Grau epistêmico da responsabilidade (sempre `probable` ou `unknown`).
    pub epistemic_status: EpistemicStatus,
}

/// Componente estrutural reconhecido na árvore analisada.
///
/// `id` é herdado de `ComponentObservation.id` (`manifest:<manifest_path>` ou
/// `path:<chave_relativa>`), portanto independe de linha e ordem de enumeração.
/// `limitations` prosaicas não entram aqui (ficam em `StructuralSnapshot.limitations`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotComponent {
    /// Identificador estável do componente.
    pub id: String,
    /// Nome legível sanitizado.
    pub name: String,
    /// Origem do componente.
    pub origin: SnapshotComponentOrigin,
    /// Diretórios associados (`Directory`), ordenados e sem duplicatas.
    pub paths: Vec<String>,
    /// ID do componente pai, quando existir (FK validada em `components`).
    pub parent: Option<String>,
    /// Arquivos inventariados no componente.
    pub files: usize,
    /// Extensões do componente e analisadores, ordenadas por extensão.
    pub languages: Vec<SnapshotLanguage>,
    /// Ecossistemas declarados, ordenados e sem duplicatas.
    pub ecosystems: Vec<String>,
    /// Sinais de ecossistema sem evidências textuais cruas.
    pub ecosystem_signals: Vec<SnapshotEcosystemSignal>,
    /// Pacotes declarados que sustentam o componente.
    pub packages: Vec<SnapshotDeclaredPackage>,
    /// Papéis sugeridos (`unknown` quando insuficientes), ordenados e sem duplicatas.
    pub roles: Vec<SnapshotRole>,
    /// Confiança agregada do papel sugerido.
    pub role_confidence: SnapshotConfidence,
    /// Evidência tipada por papel (sem prosa), ordenada e sem duplicatas.
    pub role_evidence: Vec<SnapshotRoleEvidence>,
    /// Responsabilidades prováveis por diretório interno.
    pub directory_responsibilities: Vec<SnapshotDirectoryResponsibility>,
    /// `observed` para limite declarado em manifesto; `probable` para diretório inferido.
    pub epistemic_status: EpistemicStatus,
}

/// Relação direcional entre dois componentes distintos (`source != target`).
///
/// Derivada de `candidates.observed_dependencies` com `resolution == resolved` e
/// `resolved_path` presente, mapeados por `discovery::components::component_for_path`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotComponentRelation {
    /// Identificador determinístico `"{source}->{target}"`.
    pub id: String,
    /// ID do componente de origem (FK em `components`).
    pub source: String,
    /// ID do componente de destino (FK em `components`).
    pub target: String,
}

/// Classificação de resolução de uma dependência observada de arquivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotDependencyResolution {
    /// Associada a arquivo interno (`resolved_path = Some`) ou a candidato de módulo (`resolved_path = None`).
    Resolved,
    /// Caminho relativo ou especificador sem destino interno encontrado (nunca externo).
    Unresolved,
    /// Destino fora dos limites internos conhecidos.
    External,
    /// Mais de um destino interno possível (nunca tratado como externo).
    Ambiguous,
    /// Sem `DiscoveryCandidates` não há classificação de resolução confiável.
    Unclassified,
}

/// Dependência direta entre arquivos (sem linha nem evidência textual).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotFileDependency {
    /// Arquivo de origem (`File`).
    pub source: String,
    /// Especificador/destino observado, sanitizado e sem posição `:linha`.
    pub target: String,
    /// Classificação de resolução preservada explicitamente.
    pub resolution: SnapshotDependencyResolution,
    /// Arquivo resolvido (`File`); `Some` implica `resolution == resolved`
    /// (quando `resolution == resolved` e `None`, o alvo é candidato de módulo).
    pub resolved_path: Option<String>,
}

/// Tipo de aresta de módulo declarado no contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotModuleDependencyKind {
    /// Dependência permitida pelo contrato.
    Allowed,
    /// Dependência proibida pelo contrato.
    Forbidden,
    /// Destino não resolvido em módulo do contrato (nunca convertido em externo).
    Unresolved,
}

/// Aresta entre módulos do contrato (presente no modo conformidade).
///
/// `from` e `to` são nomes de módulos do contrato (não caminhos); `path` é o
/// arquivo de origem onde a importação ocorreu. Linha, `detail` e `evidence` são omitidos.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotModuleDependency {
    /// Módulo de origem conforme contrato.
    pub from: String,
    /// Módulo/destino de destino conforme contrato ou especificador não resolvido.
    pub to: String,
    /// Classificação de conformidade da aresta.
    pub kind: SnapshotModuleDependencyKind,
    /// Arquivo de origem da declaração (`File`).
    pub path: String,
}

/// Estado determinístico de relação com pacote externo/workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotExternalPackageState {
    /// Built-in da linguagem/runtime.
    Builtin,
    /// Declarado em manifesto.
    Declared,
    /// Sem declaração verificável encontrada.
    Unconfirmed,
    /// Pacote local de workspace.
    WorkspaceLocal,
}

/// Relação com pacote externo (sem linha nem `evidence` de código).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotExternalPackage {
    /// Especificador observado no código, sanitizado.
    pub specifier: String,
    /// Nome-base do pacote, sanitizado.
    pub base_name: String,
    /// Estado explícito (não confundido com aresta interna).
    pub state: SnapshotExternalPackageState,
    /// Arquivo onde o pacote foi referenciado (`File`).
    pub path: String,
}

/// Componentes fortemente conectados cíclicos.
///
/// Usa `rules::find_cyclic_components` (Tarjan iterativo determinístico), que
/// **inclui auto-laços (self-loops)**, igual a `dep.cycle`:
/// - `file_cycles`: grafo de `file_dependencies` `resolved` com `resolved_path` `Some`;
/// - `component_cycles`: grafo de `component_relations`;
/// - `module_cycles`: exatamente `rules::build_adjacency(analysis)` (`allowed`/`forbidden`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotCycles {
    /// Ciclos de arquivos (cada componente ordenado; lista de componentes ordenada).
    pub file_cycles: Vec<Vec<String>>,
    /// Ciclos entre componentes.
    pub component_cycles: Vec<Vec<String>>,
    /// Ciclos entre módulos do contrato.
    pub module_cycles: Vec<Vec<String>>,
}

/// Tipo de integração observada entre processos/componentes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotIntegrationKind {
    /// Chamada `invoke` do frontend Tauri.
    TauriInvoke,
    /// Comando Tauri declarado/registrado no backend.
    TauriCommand,
    /// Invocação da CLI pela extensão.
    CliInvocation,
    /// Rota HTTP literal no backend.
    HttpRoute,
    /// Chamada HTTP no cliente/frontend.
    HttpCall,
}

/// Estado da extração de integração dentro do subconjunto sintático reconhecido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotIntegrationState {
    /// Os dois lados foram extraídos como literais e correspondem.
    Matched,
    /// Sinais compatíveis sem certeza completa.
    Probable,
    /// Destino externo literal identificável.
    External,
    /// Chamada literal sem par local comprovável (não significa externa).
    Unresolved,
    /// Mais de um destino local possível.
    Ambiguous,
    /// Expressão dinâmica ou tipo ambíguo; exige revisão humana.
    NeedsReview,
}

/// Relação de integração entre processos (sem linha, `detail` ou `evidence`).
///
/// `component` pode ser rótulo especializado (`desktop-frontend`, etc.), por isso
/// não é FK obrigatória de `components[].id`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotIntegration {
    /// Componente ou rótulo especializado de origem, sanitizado.
    pub component: String,
    /// Tipo da integração.
    pub kind: SnapshotIntegrationKind,
    /// Arquivo onde a integração foi observada (`File`).
    pub source: String,
    /// Alvo literal sanitizado (sem query/fragmento em HTTP) ou marcador fixo `<...>`.
    pub target: String,
    /// Estado sintático exato da extração.
    pub state: SnapshotIntegrationState,
    /// Grau epistêmico derivado deterministicamente de `state`.
    pub epistemic_status: EpistemicStatus,
}

/// Evidência curta de hipótese de padrão (sem linha; `path` pode ser arquivo ou diretório).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotPatternEvidence {
    /// Caminho relativo (`File` ou `Directory`) associado à evidência.
    pub path: String,
    /// Motivo determinístico sanitizado, sem número de linha.
    pub detail: String,
}

/// Estado original de uma hipótese de padrão arquitetural (`ArchitecturePatternState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotPatternState {
    /// Mais de um tipo de evidência convergiu (hipótese forte, nunca aprovação).
    Observed,
    /// Sinais compatíveis, porém insuficientes para hipótese forte.
    Possible,
    /// Não há sinais suficientes.
    NotEnoughEvidence,
}

/// Hipótese de padrão arquitetural (nunca selo de qualidade nem aprovação).
///
/// `state` preserva a força da hipótese original; `epistemic_status` indica o grau
/// de sustentação da hipótese (`NotEnoughEvidence` -> `unknown`, `Possible` -> `probable`,
/// `Observed` -> `observed` **como hipótese observada**, nunca conformidade aprovada).
/// `evidence` respeita a amostra prévia de até 24 itens do detector original.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotPattern {
    /// Identificador estável (`pattern.*`).
    pub id: String,
    /// Nome legível do padrão.
    pub name: String,
    /// Estado original da hipótese.
    pub state: SnapshotPatternState,
    /// Confiança qualitativa tipada.
    pub confidence: SnapshotConfidence,
    /// Grau epistêmico da hipótese.
    pub epistemic_status: EpistemicStatus,
    /// Evidências sem linha, ordenadas e sem duplicatas.
    pub evidence: Vec<SnapshotPatternEvidence>,
    /// Contradições sanitizadas e sem posição `:linha`, ordenadas e sem duplicatas.
    pub contradictions: Vec<String>,
}

/// Categoria da evidência que originou um módulo candidato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotCandidateCategory {
    /// Limite declarado em manifesto reconhecido.
    Direct,
    /// Agrupamento heurístico por diretório.
    InferredPath,
    /// Evidências conflitantes entre candidatos.
    Ambiguous,
}

/// Módulo candidato sugerido; `needs_confirmation` é sempre `true`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotCandidateModule {
    /// Nome sugerido sanitizado.
    pub name: String,
    /// Padrão glob relativo compatível com `architecture.modules[].path` (`Pattern`).
    pub path: String,
    /// Categoria de origem da sugestão.
    pub category: SnapshotCandidateCategory,
    /// Grau epistêmico: `unknown` para `ambiguous`, `probable` para os demais.
    pub epistemic_status: EpistemicStatus,
    /// Sempre `true` — candidato nunca é módulo aprovado.
    pub needs_confirmation: bool,
}

/// Conflito de descoberta preservado para decisão humana (epistemicamente `unknown`).
///
/// `subject` pode ser um especificador ou nome de módulo, por isso é texto
/// sanitizado e não `PathKind::File`. `detail` prosaico é omitido de `content`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotAmbiguity {
    /// Arquivo, especificador ou nome que originou o conflito, sanitizado.
    pub subject: String,
    /// Opções envolvidas, sanitizadas, ordenadas e sem duplicatas.
    pub options: Vec<String>,
}

/// Ecossistema do manifesto lido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotManifestEcosystem {
    /// `package.json`.
    Npm,
    /// `pyproject.toml`.
    Python,
    /// `go.mod`.
    Go,
}

/// Resultado da leitura declarativa do manifesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotManifestStatus {
    /// Subconjunto suportado extraído.
    Parsed,
    /// Manifesto não pôde ser interpretado.
    Malformed,
    /// Formato fora do subconjunto suportado.
    Unsupported,
}

/// Papel da dependência declarada em manifesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotDependencyScope {
    /// Dependência de execução.
    Runtime,
    /// Dependência de desenvolvimento.
    Development,
    /// Dependência de peer.
    Peer,
    /// Dependência opcional.
    Optional,
    /// Grupo de dependências opcionais PEP 621.
    OptionalGroup,
    /// Relação de workspace.
    Workspace,
    /// `require` de `go.mod`.
    Require,
    /// `replace` de `go.mod`.
    Replace,
    /// `exclude` de `go.mod`.
    Exclude,
}

/// Destino declarado da dependência de manifesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotDependencyDestination {
    /// Pacote externo.
    External,
    /// Pacote local reconhecido em workspace/substituição relativa.
    LocalWorkspace,
}

/// Pacote local declarado por manifesto (sem `evidence`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotLocalPackage {
    /// Nome declarado.
    pub name: String,
    /// Versão declarada sanitizada, quando houver.
    pub version: Option<String>,
    /// Manifesto de origem (`File`).
    pub manifest_path: String,
    /// Padrão glob de caminho do código do pacote (`Pattern`, por exemplo `src/**`).
    pub source_path: String,
}

/// Dependência declarada em manifesto (sem `line` nem `evidence`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotManifestDependency {
    /// Manifesto que declarou a dependência (`File`).
    pub source_manifest: String,
    /// Nome normalizado da dependência.
    pub name: String,
    /// Especificação de versão declarada, sanitizada (`mask_secrets`).
    pub version: String,
    /// Papel da dependência.
    pub scope: SnapshotDependencyScope,
    /// Destino local ou externo.
    pub destination: SnapshotDependencyDestination,
    /// Grupo opcional, quando existir.
    pub group: Option<String>,
}

/// Observação estrutural de um manifesto (limitações prosaicas ficam no topo do snapshot).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotManifest {
    /// Ecossistema do manifesto.
    pub ecosystem: SnapshotManifestEcosystem,
    /// Caminho relativo do manifesto (`File`).
    pub path: String,
    /// Estado da leitura (`malformed`/`unsupported` geram aviso de compatibilidade).
    pub status: SnapshotManifestStatus,
    /// Pacotes locais declarados.
    pub local_packages: Vec<SnapshotLocalPackage>,
    /// Dependências declaradas.
    pub dependencies: Vec<SnapshotManifestDependency>,
}

/// Pacote de um workspace Cargo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotWorkspacePackage {
    /// Nome do pacote.
    pub name: String,
    /// Manifesto `Cargo.toml` do pacote (`File`).
    pub manifest_path: String,
}

/// Resumo do workspace Cargo observado em `analysis.workspace` (Rust).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotCargoWorkspace {
    /// Pacotes do workspace, ordenados e sem duplicatas.
    pub packages: Vec<SnapshotWorkspacePackage>,
    /// Dependências externas declaradas, ordenadas e sem duplicatas.
    pub declared_dependencies: Vec<String>,
}

/// Quantidade de arquivos de código incluídos por extensão sem analisador.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotExtensionCount {
    /// Extensão sem o ponto inicial.
    pub extension: String,
    /// Quantidade de arquivos incluídos.
    pub files: usize,
}

/// Motivo de entrada não incluída no inventário (`SkipReason` tipado em snake_case).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotSkipReason {
    /// Ignorado por padrão de diretório.
    DefaultIgnored,
    /// Excluído por `scan.exclude`.
    Excluded,
    /// Fora de `scan.include`.
    NotIncluded,
    /// Link simbólico não seguido.
    Symlink,
    /// Entrada inacessível.
    Inaccessible,
    /// Tipo/entrada não tratada pelo inventário.
    Unsupported,
}

impl SnapshotSkipReason {
    /// Ordem fixa dos seis motivos em `coverage.skips`.
    pub const ALL: [Self; 6] = [
        Self::DefaultIgnored,
        Self::Excluded,
        Self::NotIncluded,
        Self::Symlink,
        Self::Inaccessible,
        Self::Unsupported,
    ];

    /// Indica se o motivo reduz cobertura (espelha `SkipReason::reduces_coverage`).
    pub fn reduces_coverage(self) -> bool {
        matches!(self, Self::Symlink | Self::Inaccessible | Self::Unsupported)
    }
}

/// Contagem por motivo de exclusão/omissão da varredura.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotSkipCount {
    /// Motivo tipado.
    pub reason: SnapshotSkipReason,
    /// Quantidade de entradas com esse motivo.
    pub count: usize,
    /// Se o motivo reduz cobertura (symlink, inacessível ou não suportado).
    pub reduces_coverage: bool,
}

/// Cobertura real da análise, linguagens, exclusões e presença de candidatos.
///
/// Toda contagem e lista aqui faz parte de `content_hash`: mudança de cobertura
/// muda o conteúdo estrutural e gera aviso explícito em `compatibility_with`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotCoverage {
    /// Arquivos de código incluídos (`analyzed + not_analyzed`).
    pub code_files_included: usize,
    /// Arquivos de código processados por analisador determinístico.
    pub code_files_analyzed: usize,
    /// Arquivos de código incluídos não analisados.
    pub code_files_not_analyzed: usize,
    /// `true` se e somente se `code_files_not_analyzed > 0`.
    pub partial: bool,
    /// Extensões de código conhecidas sem analisador, ordenadas por extensão.
    pub unsupported_code_extensions: Vec<SnapshotExtensionCount>,
    /// Todas as extensões inventariadas (`inventory.files`) e seu analisador, ordenadas.
    pub languages: Vec<SnapshotLanguage>,
    /// Seis motivos de skip na ordem de `SnapshotSkipReason::ALL`, com contagens.
    pub skips: Vec<SnapshotSkipCount>,
    /// Caminhos dos arquivos inventariados (`File`), ordenados, sem `size` (volátil a linhas).
    pub inventoried_files: Vec<String>,
    /// Caminhos relativos excluídos por `Excluded` ou `NotIncluded` (arquivo ou diretório), ordenados.
    pub excluded_paths: Vec<String>,
    /// Se `DiscoveryCandidates` foi fornecido ao construir o snapshot.
    pub candidates_included: bool,
}

/// Payload estrutural canônico: única parte coberta por `content_hash`.
///
/// Todos os vetores são ordenados e sem duplicatas (exceto que chaves únicas
/// como `id`/`path` são estritamente crescentes), e nenhum `Option` é omitido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotContent {
    /// Modo estrutural da análise (`discovery` ou `compliance`).
    pub mode: SnapshotMode,
    /// Estado do contrato no momento da análise.
    pub contract: SnapshotContractStatus,
    /// Componentes reconhecidos, ordenados por `id`.
    pub components: Vec<SnapshotComponent>,
    /// Relações entre componentes, ordenadas por `id`.
    pub component_relations: Vec<SnapshotComponentRelation>,
    /// Dependências observadas entre arquivos (ou fallback `unclassified`), ordenadas.
    pub file_dependencies: Vec<SnapshotFileDependency>,
    /// Nomes de módulos declarados no contrato, ordenados e sem duplicatas.
    pub declared_modules: Vec<String>,
    /// Arestas entre módulos do contrato, ordenadas e sem duplicatas.
    pub module_dependencies: Vec<SnapshotModuleDependency>,
    /// Relações com pacotes externos/workspace, ordenadas e sem duplicatas.
    pub external_packages: Vec<SnapshotExternalPackage>,
    /// Ciclos de arquivos, componentes e módulos.
    pub cycles: SnapshotCycles,
    /// Integrações entre processos observadas, ordenadas e sem duplicatas.
    pub integrations: Vec<SnapshotIntegration>,
    /// Hipóteses de padrões arquiteturais, ordenadas por `id`.
    pub patterns: Vec<SnapshotPattern>,
    /// Módulos candidatos sugeridos (todos `needs_confirmation = true`), ordenados.
    pub candidate_modules: Vec<SnapshotCandidateModule>,
    /// Ambiguidades pendentes de decisão humana, ordenadas e sem duplicatas.
    pub ambiguities: Vec<SnapshotAmbiguity>,
    /// Manifestos lidos (npm, Python, Go), ordenados por `path`.
    pub manifests: Vec<SnapshotManifest>,
    /// Workspace Cargo observado, quando presente.
    pub cargo_workspace: Option<SnapshotCargoWorkspace>,
    /// Cobertura, linguagens, exclusões e limites estruturais de análise.
    pub coverage: SnapshotCoverage,
}

/// Snapshot estrutural completo, serializável de forma versionada e canônica.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructuralSnapshot {
    /// Versão do schema do snapshot (`SNAPSHOT_SCHEMA_VERSION`).
    pub schema_version: u32,
    /// Motor e versão que produziram o snapshot (fora do hash; bloqueio de compatibilidade).
    pub engine: SnapshotEngine,
    /// Identidade lógica e raiz relativa do projeto (fora do hash; bloqueio de compatibilidade).
    pub project: SnapshotProject,
    /// Horário da captura fornecido pelo chamador (fora do hash; nunca afeta `content`).
    pub captured_at: Option<String>,
    /// Proveniência Git fornecida pelo chamador (fora do hash; nunca atribui sujeira a commit).
    pub provenance: Option<SnapshotProvenance>,
    /// Ressalvas humanas sanitizadas, ordenadas e sem duplicatas (fora do hash).
    pub limitations: Vec<String>,
    /// Conteúdo arquitetural observado e cobertura.
    pub content: SnapshotContent,
    /// SHA-256 hexadecimal (64 caracteres minúsculos) de `serde_json::to_vec(&content)`.
    pub content_hash: String,
}

/// Resultado detalhado de verificação de compatibilidade entre dois snapshots.
///
/// `blockers` impedem comparação automática; `warnings` exigem cautela interpretativa
/// mas não bloqueiam (`ensure_compatible_with` retorna `warnings` em `Ok`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatibilityReport {
    /// Motivos que impedem diff estrutural automático (ordenados de forma fixa).
    pub blockers: Vec<String>,
    /// Ressalvas de cobertura/ambiguidade (ordenadas de forma fixa).
    pub warnings: Vec<String>,
}

impl CompatibilityReport {
    /// `true` quando não há bloqueios (`warnings` podem existir).
    pub fn is_compatible(&self) -> bool {
        self.blockers.is_empty()
    }
}

impl StructuralSnapshot {
    /// Constrói snapshot a partir de um `DiscoveryReport` sem modificá-lo.
    pub fn from_discovery_report(
        report: &crate::audit::DiscoveryReport,
        options: SnapshotOptions,
    ) -> Result<Self, SnapshotError> {
        Self::from_analysis(
            &report.inventory,
            &report.analysis,
            Some(&report.candidates),
            report.mode,
            report.contract.clone(),
            options,
        )
    }

    /// Constrói snapshot a partir de inventário, análise e candidatos opcionais.
    ///
    /// - `mode == Checkup` retorna `SnapshotError::UnsupportedMode`.
    /// - Suporta `discovery` sem contrato, `discovery` com contrato presente e
    ///   `compliance` com ou sem contrato válido (combinando `mode`/`contract`
    ///   como `execution_mode_label` prevê).
    /// - Com `candidates == None`, campos dependentes de topologia ficam vazios,
    ///   `file_dependencies` usa fallback de arestas `observed` com
    ///   `resolution == unclassified` e `limitations` declara a perda de cobertura.
    /// - Não lê relógio, Git ou `auditor.toml` e não escreve arquivo algum.
    pub fn from_analysis(
        inventory: &crate::discovery::Inventory,
        analysis: &crate::analysis::Analysis,
        candidates: Option<&crate::discovery::candidates::DiscoveryCandidates>,
        mode: crate::audit::ExecutionMode,
        contract: crate::audit::ContractStatus,
        options: SnapshotOptions,
    ) -> Result<Self, SnapshotError> {
        let snapshot_mode = match mode {
            crate::audit::ExecutionMode::Discovery => SnapshotMode::Discovery,
            crate::audit::ExecutionMode::Compliance => SnapshotMode::Compliance,
            crate::audit::ExecutionMode::Checkup => {
                return Err(SnapshotError::UnsupportedMode {
                    mode: "checkup".to_owned(),
                });
            }
        };

        let root_label = match options.root_label.as_deref() {
            Some(label) => normalize_path_for(label, PathKind::Directory, "project.root")?,
            None => ".".to_owned(),
        };
        let project_name = match options.project_name.as_deref() {
            Some(name) => {
                let clean = sanitize::sanitize_text(name, Some(&inventory.root));
                if clean.is_empty() {
                    return Err(invalid_field("project.name", "nome do projeto vazio"));
                }
                clean
            }
            None => inventory
                .root
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .filter(|name| !name.is_empty())
                .map(|name| sanitize::sanitize_text(&name, Some(&inventory.root)))
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| "projeto".to_owned()),
        };

        let contract_status = match &contract {
            crate::audit::ContractStatus::Missing => SnapshotContractStatus::Missing,
            crate::audit::ContractStatus::Present { schema_version } => {
                SnapshotContractStatus::Present {
                    schema_version: *schema_version,
                }
            }
        };

        let (content, raw_limitations) = build::build_content(
            inventory,
            analysis,
            candidates,
            snapshot_mode,
            contract_status,
        )?;
        let mut limitations: Vec<String> = raw_limitations
            .iter()
            .map(|item| sanitize::sanitize_text(item, Some(&inventory.root)))
            .collect();

        limitations.extend(
            options
                .extra_limitations
                .iter()
                .map(|item| sanitize::sanitize_text(item, Some(&inventory.root))),
        );
        limitations.push(
            "snapshot descreve arquitetura observada dentro da cobertura dos analisadores; não aprova arquitetura nem substitui contrato"
                .to_owned(),
        );
        limitations.push(
            "ciclos incluem auto-laços (self-loops); file_cycles usa somente dependências de arquivo resolved com arquivo destino conhecido"
                .to_owned(),
        );
        if content.coverage.partial {
            limitations.push(format!(
                "cobertura parcial: {} arquivo(s) de código incluídos não foram analisados",
                content.coverage.code_files_not_analyzed
            ));
        }
        if let Some(extra) = provenance_limitation(&options.provenance) {
            limitations.push(extra.to_owned());
        }
        for language in &content.coverage.languages {
            if language.analyzer.is_none() {
                limitations.push(format!(
                    "extensão '{}' sem analisador determinístico ({} arquivo(s) inventariado(s)): ausência de mudança não pode ser afirmada nesta linguagem",
                    language.extension, language.files
                ));
            }
        }
        limitations.sort();
        limitations.dedup();
        limitations.retain(|item| !item.is_empty());

        let captured_at = match options.captured_at {
            Some(value) => {
                let trimmed = value.trim();
                if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
                    return Err(invalid_field(
                        "captured_at",
                        "horário de captura não pode ser vazio nem conter caracteres de controle",
                    ));
                }
                Some(trimmed.to_owned())
            }
            None => None,
        };

        let provenance = options.provenance.map(normalize_provenance);
        let content_hash = compute_content_hash(&content)?;

        let snapshot = Self {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            engine: SnapshotEngine {
                name: crate::CORE_NAME.to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
            },
            project: SnapshotProject {
                id: project_id_for(&project_name, &root_label),
                name: project_name,
                root: root_label,
            },
            captured_at,
            provenance,
            limitations,
            content,
            content_hash,
        };
        snapshot.validate()?;
        Ok(snapshot)
    }

    /// Serializa em JSON compacto e determinístico após validar tudo e reconferir o hash.
    pub fn to_json(&self) -> Result<String, SnapshotError> {
        self.validate()?;
        self.ensure_valid_hash()?;
        serde_json::to_string(self).map_err(|error| SnapshotError::Serialization {
            message: error.to_string(),
        })
    }

    /// Lê snapshot de JSON rejeitando versão incompatível, campos desconhecidos,
    /// invariantes violadas e `content_hash` divergente.
    ///
    /// Ordem explícita das etapas:
    /// 1. parse `serde_json::Value` (`InvalidFormat` se inválido ou não objeto);
    /// 2. leitura de `schema_version` inteiro não negativo e comparação com
    ///    `SNAPSHOT_SCHEMA_VERSION` antes do parse tipado (`UnsupportedSchemaVersion`);
    /// 3. verificação explícita de chaves exatas nos enums com tag interna
    ///    (`content.contract`, `provenance`, `provenance.state`) — necessária porque
    ///    `deny_unknown_fields` do serde não rejeita chaves extras em variantes
    ///    unitárias desses enums (`missing`, `clean`) — seguida de desserialização
    ///    tipada com `deny_unknown_fields` (`UnknownOrInvalidField`);
    /// 4. `validate()` completo (caminhos, OIDs, FKs, canonicalização, redações);
    /// 5. recomputo de `content_hash` (`ContentHashMismatch`).
    pub fn from_json(json: &str) -> Result<Self, SnapshotError> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|error| SnapshotError::InvalidFormat {
                message: error.to_string(),
            })?;
        let object = value
            .as_object()
            .ok_or_else(|| SnapshotError::InvalidFormat {
                message: "JSON de snapshot deve ser um objeto".to_owned(),
            })?;
        let version_value = object
            .get("schema_version")
            .ok_or_else(|| invalid_field("schema_version", "campo obrigatório ausente"))?;
        let version = version_value.as_u64().ok_or_else(|| {
            invalid_field(
                "schema_version",
                "schema_version deve ser inteiro não negativo",
            )
        })?;
        if version != u64::from(SNAPSHOT_SCHEMA_VERSION) {
            return Err(SnapshotError::UnsupportedSchemaVersion {
                found: version,
                supported: SNAPSHOT_SCHEMA_VERSION,
            });
        }

        ensure_exact_keys_in_tagged_enums(&value)?;

        let snapshot: Self = serde_json::from_value(value).map_err(|error| {
            SnapshotError::UnknownOrInvalidField {
                message: error.to_string(),
            }
        })?;
        snapshot.validate()?;
        snapshot.ensure_valid_hash()?;
        Ok(snapshot)
    }

    /// Recomputa o hash SHA-256 de `self.content` (útil para auditoria ou debug).
    pub fn recompute_content_hash(&self) -> Result<String, SnapshotError> {
        compute_content_hash(&self.content)
    }

    /// Valida schema, tipos já desserializados, caminhos, OIDs, FKs, ordenação
    /// canônica, mapeamentos epistêmicos e redações obrigatórias.
    ///
    /// Não recomputa ciclos nem reexecuta analisadores (o hash garante integridade
    /// do payload; `ensure_valid_hash`/`from_json` conferem `content_hash`).
    pub fn validate(&self) -> Result<(), SnapshotError> {
        if self.schema_version != SNAPSHOT_SCHEMA_VERSION {
            return Err(SnapshotError::UnsupportedSchemaVersion {
                found: u64::from(self.schema_version),
                supported: SNAPSHOT_SCHEMA_VERSION,
            });
        }
        check_nonempty_trimmed(&self.engine.name, "engine.name")?;
        check_nonempty_trimmed(&self.engine.version, "engine.version")?;
        check_nonempty_trimmed(&self.project.name, "project.name")?;
        validate_path_for(&self.project.root, PathKind::Directory, "project.root")?;
        if self.project.id != project_id_for(&self.project.name, &self.project.root) {
            return Err(invalid_field(
                "project.id",
                "id não corresponde ao hash determinístico de project.name e project.root",
            ));
        }
        if let Some(captured_at) = &self.captured_at {
            check_nonempty_trimmed(captured_at, "captured_at")?;
        }
        if let Some(provenance) = &self.provenance {
            validate_provenance(provenance)?;
        }
        check_sorted_unique(&self.limitations, "limitations")?;
        for item in &self.limitations {
            check_nonempty_trimmed(item, "limitations[]")?;
        }
        if self.content_hash.len() != 64
            || !self
                .content_hash
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(invalid_field(
                "content_hash",
                "content_hash deve ter 64 caracteres hexadecimais minúsculos",
            ));
        }
        self.content.validate()
    }

    /// Avalia bloqueios e avisos de comparação automática com outro snapshot.
    ///
    /// Bloqueios: `schema_version`, `engine.name`, `engine.version` (política
    /// conservadora: versão de parser/analisador diferente invalida diff direto),
    /// `project.id`, `project.name`, `project.root`, `content.mode` e
    /// `content.contract` diferentes.
    ///
    /// Avisos (não bloqueiam): cobertura parcial, extensões sem analisador,
    /// mudança no conjunto de extensões/analisadores/contagens por extensão,
    /// skips que reduzem cobertura, `DiscoveryCandidates` ausente, manifestos
    /// `malformed`/`unsupported` e ambiguidades pendentes.
    pub fn compatibility_with(&self, other: &Self) -> CompatibilityReport {
        let mut blockers = Vec::new();
        let mut warnings = Vec::new();

        if self.schema_version != other.schema_version {
            blockers.push(format!(
                "schema_version difere ({} vs {})",
                self.schema_version, other.schema_version
            ));
        }
        if self.engine.name != other.engine.name {
            blockers.push(format!(
                "motor difere ({} vs {})",
                self.engine.name, other.engine.name
            ));
        }
        if self.engine.version != other.engine.version {
            blockers.push(format!(
                "versão do motor/analisadores difere ({} vs {}): diff automático bloqueado",
                self.engine.version, other.engine.version
            ));
        }
        if self.project.id != other.project.id {
            blockers.push(format!(
                "identidade do projeto difere ({} vs {})",
                self.project.id, other.project.id
            ));
        }
        if self.project.name != other.project.name {
            blockers.push(format!(
                "nome do projeto difere ({} vs {})",
                self.project.name, other.project.name
            ));
        }
        if self.project.root != other.project.root {
            blockers.push(format!(
                "raiz relativa do projeto difere ({} vs {})",
                self.project.root, other.project.root
            ));
        }
        if self.content.mode != other.content.mode {
            blockers.push(format!(
                "modo difere ({:?} vs {:?})",
                self.content.mode, other.content.mode
            ));
        }
        if self.content.contract != other.content.contract {
            blockers.push("estado ou versão de schema do contrato difere".to_owned());
        }

        if self.content.coverage.partial || other.content.coverage.partial {
            warnings.push("cobertura parcial em pelo menos um snapshot".to_owned());
        }
        if !self.content.coverage.unsupported_code_extensions.is_empty()
            || !other
                .content
                .coverage
                .unsupported_code_extensions
                .is_empty()
        {
            warnings.push(
                "há extensões de código sem analisador em pelo menos um snapshot: ausência de mudança não pode ser afirmada nessas linguagens"
                    .to_owned(),
            );
        }

        let self_analyzers: BTreeMap<&str, Option<&str>> = self
            .content
            .coverage
            .languages
            .iter()
            .map(|lang| (lang.extension.as_str(), lang.analyzer.as_deref()))
            .collect();
        let other_analyzers: BTreeMap<&str, Option<&str>> = other
            .content
            .coverage
            .languages
            .iter()
            .map(|lang| (lang.extension.as_str(), lang.analyzer.as_deref()))
            .collect();
        if self_analyzers.keys().ne(other_analyzers.keys()) {
            warnings
                .push("conjunto de extensões inventariadas difere entre os snapshots".to_owned());
        }
        for (extension, self_analyzer) in &self_analyzers {
            if let Some(other_analyzer) = other_analyzers.get(extension)
                && self_analyzer != other_analyzer
            {
                warnings.push(format!(
                    "analisador disponível para a extensão '{extension}' difere entre os snapshots"
                ));
            }
        }

        let self_counts: BTreeMap<&str, usize> = self
            .content
            .coverage
            .languages
            .iter()
            .map(|lang| (lang.extension.as_str(), lang.files))
            .collect();
        let other_counts: BTreeMap<&str, usize> = other
            .content
            .coverage
            .languages
            .iter()
            .map(|lang| (lang.extension.as_str(), lang.files))
            .collect();
        for (extension, self_count) in &self_counts {
            if let Some(other_count) = other_counts.get(extension)
                && self_count != other_count
            {
                warnings.push(format!(
                    "quantidade de arquivos inventariados da extensão '{extension}' difere entre os snapshots"
                ));
            }
        }

        if self
            .content
            .coverage
            .skips
            .iter()
            .any(|skip| skip.reduces_coverage && skip.count > 0)
            || other
                .content
                .coverage
                .skips
                .iter()
                .any(|skip| skip.reduces_coverage && skip.count > 0)
        {
            warnings.push(
                "há entradas não varridas que reduzem cobertura (symlink/inacessível/não suportado) em pelo menos um snapshot"
                    .to_owned(),
            );
        }
        if !self.content.coverage.candidates_included || !other.content.coverage.candidates_included
        {
            warnings.push(
                "DiscoveryCandidates ausente em pelo menos um snapshot: topologia, integrações, padrões e resolução de arquivo estão incompletos"
                    .to_owned(),
            );
        }
        if self
            .content
            .manifests
            .iter()
            .chain(other.content.manifests.iter())
            .any(|manifest| manifest.status != SnapshotManifestStatus::Parsed)
        {
            warnings.push(
                "há manifestos malformed ou unsupported em pelo menos um snapshot".to_owned(),
            );
        }
        if !self.content.ambiguities.is_empty() || !other.content.ambiguities.is_empty() {
            warnings.push(
                "há ambiguidades de descoberta pendentes em pelo menos um snapshot".to_owned(),
            );
        }

        CompatibilityReport { blockers, warnings }
    }

    /// Garante compatibilidade estrutural para diff automático.
    ///
    /// Valida ambos os snapshots e seus hashes. Retorna `Err(IncompatibleSnapshots)`
    /// se houver bloqueios, ou `Ok(warnings)` com todos os avisos de cobertura caso
    /// a comparação seja permitida.
    pub fn ensure_compatible_with(&self, other: &Self) -> Result<Vec<String>, SnapshotError> {
        self.validate()?;
        other.validate()?;
        self.ensure_valid_hash()?;
        other.ensure_valid_hash()?;
        let report = self.compatibility_with(other);
        if report.is_compatible() {
            Ok(report.warnings)
        } else {
            Err(SnapshotError::IncompatibleSnapshots {
                reasons: report.blockers,
            })
        }
    }

    /// Indica se o snapshot sustenta afirmar ausência de mudança em uma extensão.
    ///
    /// Retorna `false` (não afirma ausência de mudança) quando:
    /// - a extensão não tem analisador determinístico (`analyzer_for` é `None`, ex.: `go`);
    /// - a extensão consta em `unsupported_code_extensions`;
    /// - a extensão não está presente com analisador e arquivos em `coverage.languages`;
    /// - há caminho excluído (`excluded_paths`) com essa extensão;
    /// - há skips que reduzem cobertura (`symlink`, `inaccessible`, `unsupported`).
    ///
    /// `coverage.partial` por causa de **outra** extensão (por exemplo `.go`) não
    /// impede afirmar cobertura de `.rs`, desde que não haja exclusão de `.rs` nem
    /// skips que reduzam cobertura.
    pub fn can_assert_language_unchanged(&self, extension: &str) -> bool {
        let normalized = extension
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase();
        if normalized.is_empty()
            || crate::discovery::candidates::analyzer_for(&normalized).is_none()
        {
            return false;
        }
        if self
            .content
            .coverage
            .unsupported_code_extensions
            .iter()
            .any(|entry| entry.extension.eq_ignore_ascii_case(&normalized) && entry.files > 0)
        {
            return false;
        }
        if !self.content.coverage.languages.iter().any(|language| {
            language.extension.eq_ignore_ascii_case(&normalized)
                && language.analyzer.is_some()
                && language.files > 0
        }) {
            return false;
        }
        let suffix = format!(".{normalized}");
        if self
            .content
            .coverage
            .excluded_paths
            .iter()
            .any(|path| path.to_ascii_lowercase().ends_with(&suffix))
        {
            return false;
        }
        !self
            .content
            .coverage
            .skips
            .iter()
            .any(|skip| skip.reduces_coverage && skip.count > 0)
    }

    fn ensure_valid_hash(&self) -> Result<(), SnapshotError> {
        let computed = compute_content_hash(&self.content)?;
        if computed != self.content_hash {
            return Err(SnapshotError::ContentHashMismatch {
                computed,
                declared: self.content_hash.clone(),
            });
        }
        Ok(())
    }
}

/// Calcula `content_hash`: SHA-256 hexadecimal minúsculo da serialização compacta de `content`.
///
/// Como todos os campos de `SnapshotContent` e seus filhos têm ordem fixa de
/// declaração, nenhum `skip_serializing_if` e todas as coleções são canônicas,
/// a string JSON é determinística para o mesmo conteúdo.
pub fn compute_content_hash(content: &SnapshotContent) -> Result<String, SnapshotError> {
    let bytes = serde_json::to_vec(content).map_err(|error| SnapshotError::Serialization {
        message: error.to_string(),
    })?;
    Ok(sha256_hex(&bytes))
}

/// Calcula SHA-256 hexadecimal minúsculo de bytes arbitrários.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    out
}

/// Fórmula canônica de `project.id`: `project:` + primeiros 32 hex de SHA-256(`name\0root`).
pub fn project_id_for(name: &str, root: &str) -> String {
    let input = format!("{name}\0{root}");
    let hash = sha256_hex(input.as_bytes());
    format!("project:{}", &hash[..32])
}

impl SnapshotContent {
    fn validate(&self) -> Result<(), SnapshotError> {
        self.coverage.validate()?;
        check_sorted_unique(&self.declared_modules, "content.declared_modules")?;
        for module in &self.declared_modules {
            check_nonempty_trimmed(module, "content.declared_modules[]")?;
        }

        let mut component_ids = BTreeSet::new();
        for (index, component) in self.components.iter().enumerate() {
            check_nonempty_trimmed(&component.id, "content.components[].id")?;
            component_ids.insert(component.id.as_str());
            let field = format!("content.components[{index}]");
            check_nonempty_trimmed(&component.name, &format!("{field}.name"))?;
            check_sorted_unique(&component.paths, &format!("{field}.paths"))?;
            if component.paths.is_empty() {
                return Err(invalid_field(
                    &format!("{field}.paths"),
                    "componente sem diretório",
                ));
            }
            for path in &component.paths {
                validate_path_for(path, PathKind::Directory, &format!("{field}.paths"))?;
            }
            check_languages(&component.languages, &format!("{field}.languages"))?;
            check_sorted_unique(&component.ecosystems, &format!("{field}.ecosystems"))?;
            for ecosystem in &component.ecosystems {
                check_nonempty_trimmed(ecosystem, &format!("{field}.ecosystems[]"))?;
            }
            for signal in &component.ecosystem_signals {
                check_nonempty_trimmed(
                    signal.name.as_str(),
                    &format!("{field}.ecosystem_signals.name"),
                )?;
                check_sorted_unique(
                    &signal.origins,
                    &format!("{field}.ecosystem_signals.origins"),
                )?;
            }
            check_sorted_unique(
                &component.ecosystem_signals,
                &format!("{field}.ecosystem_signals"),
            )?;
            check_sorted_unique(&component.packages, &format!("{field}.packages"))?;
            for package in &component.packages {
                check_nonempty_trimmed(&package.name, &format!("{field}.packages.name"))?;
                check_nonempty_trimmed(&package.ecosystem, &format!("{field}.packages.ecosystem"))?;
                validate_path_for(
                    &package.manifest_path,
                    PathKind::File,
                    &format!("{field}.packages.manifest_path"),
                )?;
                validate_path_for(
                    &package.source_path,
                    PathKind::Directory,
                    &format!("{field}.packages.source_path"),
                )?;
            }
            check_sorted_unique(&component.roles, &format!("{field}.roles"))?;
            check_sorted_unique(&component.role_evidence, &format!("{field}.role_evidence"))?;
            for evidence in &component.role_evidence {
                let expected = role_epistemic_status(evidence.role, evidence.confidence);
                if evidence.epistemic_status != expected {
                    return Err(invalid_field(
                        &format!("{field}.role_evidence.epistemic_status"),
                        "epistemic_status incoerente com role/confidence",
                    ));
                }
            }
            check_sorted_unique(
                &component.directory_responsibilities,
                &format!("{field}.directory_responsibilities"),
            )?;
            for responsibility in &component.directory_responsibilities {
                validate_path_for(
                    &responsibility.path,
                    PathKind::Directory,
                    &format!("{field}.directory_responsibilities.path"),
                )?;
                check_sorted_unique(
                    &responsibility.candidates,
                    &format!("{field}.directory_responsibilities.candidates"),
                )?;
                for candidate in &responsibility.candidates {
                    check_nonempty_trimmed(
                        candidate,
                        &format!("{field}.directory_responsibilities.candidates[]"),
                    )?;
                }
                let expected = responsibility_epistemic_status(
                    responsibility.confidence,
                    &responsibility.candidates,
                );
                if responsibility.epistemic_status != expected {
                    return Err(invalid_field(
                        &format!("{field}.directory_responsibilities.epistemic_status"),
                        "epistemic_status incoerente com confidence/candidates",
                    ));
                }
            }
            let expected_epistemic = component_epistemic_status(component.origin);
            if component.epistemic_status != expected_epistemic {
                return Err(invalid_field(
                    &format!("{field}.epistemic_status"),
                    "epistemic_status do componente incoerente com origin",
                ));
            }
        }
        check_sorted_unique_by_key(&self.components, |item| &item.id, "content.components")?;

        let parent_map: BTreeMap<&str, &str> = self
            .components
            .iter()
            .filter_map(|component| {
                component
                    .parent
                    .as_deref()
                    .map(|parent| (component.id.as_str(), parent))
            })
            .collect();
        for (id, parent) in &parent_map {
            if !component_ids.contains(parent) {
                return Err(SnapshotError::DanglingReference {
                    field: "content.components[].parent".to_owned(),
                    id: (*parent).to_owned(),
                });
            }
            if id == parent {
                return Err(invalid_field(
                    "content.components[].parent",
                    "componente não pode ser pai de si mesmo",
                ));
            }
            let mut current = *parent;
            let mut steps = 0_usize;
            while let Some(next) = parent_map.get(current) {
                steps += 1;
                if steps > self.components.len() {
                    return Err(invalid_field(
                        "content.components[].parent",
                        "ciclo na hierarquia de componentes",
                    ));
                }
                current = next;
            }
        }

        check_sorted_unique_by_key(
            &self.component_relations,
            |item| &item.id,
            "content.component_relations",
        )?;
        for relation in &self.component_relations {
            if relation.source == relation.target {
                return Err(invalid_field(
                    "content.component_relations",
                    "relação não pode ligar componente a si mesmo (self-loop de componente não é relação entre pares distintos)",
                ));
            }
            if relation.id != format!("{}->{}", relation.source, relation.target) {
                return Err(invalid_field(
                    "content.component_relations[].id",
                    "id deve ser exatamente \"{source}->{target}\"",
                ));
            }
            for endpoint in [&relation.source, &relation.target] {
                if !component_ids.contains(endpoint.as_str()) {
                    return Err(SnapshotError::DanglingReference {
                        field: "content.component_relations".to_owned(),
                        id: endpoint.clone(),
                    });
                }
            }
        }

        check_sorted_unique(&self.file_dependencies, "content.file_dependencies")?;
        let inventoried_set: BTreeSet<&str> = self
            .coverage
            .inventoried_files
            .iter()
            .map(String::as_str)
            .collect();
        for dependency in &self.file_dependencies {
            validate_path_for(
                &dependency.source,
                PathKind::File,
                "content.file_dependencies[].source",
            )?;
            check_nonempty_trimmed(&dependency.target, "content.file_dependencies[].target")?;
            if dependency.resolution != SnapshotDependencyResolution::Resolved
                && dependency.resolved_path.is_some()
            {
                return Err(invalid_field(
                    "content.file_dependencies[].resolved_path",
                    "resolved_path só é permitido quando resolution == resolved",
                ));
            }
            if let Some(resolved) = &dependency.resolved_path {
                validate_path_for(
                    resolved,
                    PathKind::File,
                    "content.file_dependencies[].resolved_path",
                )?;
                if !inventoried_set.contains(resolved.as_str()) {
                    return Err(SnapshotError::DanglingReference {
                        field: "content.file_dependencies[].resolved_path".to_owned(),
                        id: resolved.clone(),
                    });
                }
            }
        }

        check_sorted_unique(&self.module_dependencies, "content.module_dependencies")?;
        for dependency in &self.module_dependencies {
            check_nonempty_trimmed(&dependency.from, "content.module_dependencies[].from")?;
            check_nonempty_trimmed(&dependency.to, "content.module_dependencies[].to")?;
            validate_path_for(
                &dependency.path,
                PathKind::File,
                "content.module_dependencies[].path",
            )?;
        }

        check_sorted_unique(&self.external_packages, "content.external_packages")?;
        for package in &self.external_packages {
            check_nonempty_trimmed(&package.specifier, "content.external_packages[].specifier")?;
            check_nonempty_trimmed(&package.base_name, "content.external_packages[].base_name")?;
            validate_path_for(
                &package.path,
                PathKind::File,
                "content.external_packages[].path",
            )?;
        }

        check_cycles(&self.cycles.file_cycles, "content.cycles.file_cycles")?;
        check_cycles(
            &self.cycles.component_cycles,
            "content.cycles.component_cycles",
        )?;
        check_cycles(&self.cycles.module_cycles, "content.cycles.module_cycles")?;
        for cycle in &self.cycles.component_cycles {
            for member in cycle {
                if !component_ids.contains(member.as_str()) {
                    return Err(SnapshotError::DanglingReference {
                        field: "content.cycles.component_cycles".to_owned(),
                        id: member.clone(),
                    });
                }
            }
        }
        for cycle in &self.cycles.file_cycles {
            for member in cycle {
                if !inventoried_set.contains(member.as_str()) {
                    return Err(SnapshotError::DanglingReference {
                        field: "content.cycles.file_cycles".to_owned(),
                        id: member.clone(),
                    });
                }
            }
        }

        check_sorted_unique(&self.integrations, "content.integrations")?;
        for integration in &self.integrations {
            check_nonempty_trimmed(&integration.component, "content.integrations[].component")?;
            validate_path_for(
                &integration.source,
                PathKind::File,
                "content.integrations[].source",
            )?;
            check_nonempty_trimmed(&integration.target, "content.integrations[].target")?;
            let expected = integration_epistemic_status(integration.state);
            if integration.epistemic_status != expected {
                return Err(invalid_field(
                    "content.integrations[].epistemic_status",
                    "epistemic_status incoerente com state",
                ));
            }
            match (integration.kind, integration.state) {
                (SnapshotIntegrationKind::TauriInvoke, SnapshotIntegrationState::NeedsReview) => {
                    if integration.target != DYNAMIC_EXPRESSION_PLACEHOLDER
                        && integration.target != "argumento de tipo ambíguo"
                    {
                        return Err(invalid_field(
                            "content.integrations[].target",
                            "TauriInvoke needs_review exige marcador de redação fixo",
                        ));
                    }
                }
                (SnapshotIntegrationKind::HttpCall, SnapshotIntegrationState::NeedsReview)
                    if integration.target != DYNAMIC_URL_PLACEHOLDER =>
                {
                    return Err(invalid_field(
                        "content.integrations[].target",
                        "HttpCall needs_review exige <URL dinâmica>",
                    ));
                }
                _ => {}
            }
            if matches!(
                integration.kind,
                SnapshotIntegrationKind::HttpRoute | SnapshotIntegrationKind::HttpCall
            ) && (integration.target.contains('?') || integration.target.contains('#'))
            {
                return Err(invalid_field(
                    "content.integrations[].target",
                    "alvos HTTP não podem conter query string ou fragmento",
                ));
            }
        }

        check_sorted_unique_by_key(&self.patterns, |item| &item.id, "content.patterns")?;
        for pattern in &self.patterns {
            check_nonempty_trimmed(&pattern.name, "content.patterns[].name")?;
            let expected = pattern_epistemic_status(pattern.state);
            if pattern.epistemic_status != expected {
                return Err(invalid_field(
                    "content.patterns[].epistemic_status",
                    "epistemic_status incoerente com state do padrão",
                ));
            }
            check_sorted_unique(&pattern.evidence, "content.patterns[].evidence")?;
            for evidence in &pattern.evidence {
                validate_file_or_directory_path(
                    &evidence.path,
                    "content.patterns[].evidence[].path",
                )?;
                check_nonempty_trimmed(&evidence.detail, "content.patterns[].evidence[].detail")?;
            }
            check_sorted_unique(&pattern.contradictions, "content.patterns[].contradictions")?;
            for contradiction in &pattern.contradictions {
                check_nonempty_trimmed(contradiction, "content.patterns[].contradictions[]")?;
            }
        }

        check_sorted_unique(&self.candidate_modules, "content.candidate_modules")?;
        for candidate in &self.candidate_modules {
            check_nonempty_trimmed(&candidate.name, "content.candidate_modules[].name")?;
            validate_path_for(
                &candidate.path,
                PathKind::Pattern,
                "content.candidate_modules[].path",
            )?;
            if !candidate.needs_confirmation {
                return Err(invalid_field(
                    "content.candidate_modules[].needs_confirmation",
                    "módulo candidato exige needs_confirmation = true",
                ));
            }
            let expected = candidate_epistemic_status(candidate.category);
            if candidate.epistemic_status != expected {
                return Err(invalid_field(
                    "content.candidate_modules[].epistemic_status",
                    "epistemic_status incoerente com category",
                ));
            }
        }

        check_sorted_unique(&self.ambiguities, "content.ambiguities")?;
        for ambiguity in &self.ambiguities {
            check_nonempty_trimmed(&ambiguity.subject, "content.ambiguities[].subject")?;
            check_sorted_unique(&ambiguity.options, "content.ambiguities[].options")?;
            for option in &ambiguity.options {
                check_nonempty_trimmed(option, "content.ambiguities[].options[]")?;
            }
        }

        if !self.coverage.candidates_included {
            if !self.components.is_empty()
                || !self.component_relations.is_empty()
                || !self.integrations.is_empty()
                || !self.patterns.is_empty()
                || !self.candidate_modules.is_empty()
                || !self.ambiguities.is_empty()
                || !self.manifests.is_empty()
            {
                return Err(invalid_field(
                    "content.coverage.candidates_included",
                    "candidates_included = false exige listas dependentes de DiscoveryCandidates vazias",
                ));
            }
            if self
                .file_dependencies
                .iter()
                .any(|dep| dep.resolution != SnapshotDependencyResolution::Unclassified)
            {
                return Err(invalid_field(
                    "content.file_dependencies",
                    "sem DiscoveryCandidates, file_dependencies exige resolution = unclassified",
                ));
            }
        }

        check_sorted_unique_by_key(&self.manifests, |item| &item.path, "content.manifests")?;
        for manifest in &self.manifests {
            validate_path_for(&manifest.path, PathKind::File, "content.manifests[].path")?;
            check_sorted_unique(
                &manifest.local_packages,
                "content.manifests[].local_packages",
            )?;
            for package in &manifest.local_packages {
                check_nonempty_trimmed(&package.name, "content.manifests[].local_packages.name")?;
                validate_path_for(
                    &package.manifest_path,
                    PathKind::File,
                    "content.manifests[].local_packages.manifest_path",
                )?;
                validate_path_for(
                    &package.source_path,
                    PathKind::Pattern,
                    "content.manifests[].local_packages.source_path",
                )?;
                if let Some(version) = &package.version {
                    check_nonempty_trimmed(version, "content.manifests[].local_packages.version")?;
                }
            }
            check_sorted_unique(&manifest.dependencies, "content.manifests[].dependencies")?;
            for dependency in &manifest.dependencies {
                check_nonempty_trimmed(
                    &dependency.name,
                    "content.manifests[].dependencies[].name",
                )?;
                validate_path_for(
                    &dependency.source_manifest,
                    PathKind::File,
                    "content.manifests[].dependencies[].source_manifest",
                )?;
            }
        }

        if let Some(workspace) = &self.cargo_workspace {
            check_sorted_unique(&workspace.packages, "content.cargo_workspace.packages")?;
            for package in &workspace.packages {
                check_nonempty_trimmed(&package.name, "content.cargo_workspace.packages.name")?;
                validate_path_for(
                    &package.manifest_path,
                    PathKind::File,
                    "content.cargo_workspace.packages.manifest_path",
                )?;
            }
            check_sorted_unique(
                &workspace.declared_dependencies,
                "content.cargo_workspace.declared_dependencies",
            )?;
        }

        Ok(())
    }
}

impl SnapshotCoverage {
    fn validate(&self) -> Result<(), SnapshotError> {
        let sum = self
            .code_files_analyzed
            .checked_add(self.code_files_not_analyzed)
            .ok_or_else(|| {
                invalid_field("content.coverage", "overflow em contagens de cobertura")
            })?;
        if self.code_files_included != sum {
            return Err(invalid_field(
                "content.coverage.code_files_included",
                "code_files_included deve ser igual a code_files_analyzed + code_files_not_analyzed",
            ));
        }
        if self.partial != (self.code_files_not_analyzed > 0) {
            return Err(invalid_field(
                "content.coverage.partial",
                "partial deve ser equivalente a code_files_not_analyzed > 0",
            ));
        }
        check_sorted_unique_by_key(
            &self.unsupported_code_extensions,
            |item| &item.extension,
            "content.coverage.unsupported_code_extensions",
        )?;
        for entry in &self.unsupported_code_extensions {
            if entry.files == 0
                || entry.extension.is_empty()
                || entry.extension.contains(['/', '\\'])
            {
                return Err(invalid_field(
                    "content.coverage.unsupported_code_extensions",
                    "extensão inválida ou contagem zero",
                ));
            }
        }
        check_languages(&self.languages, "content.coverage.languages")?;
        if self.skips.len() != SnapshotSkipReason::ALL.len() {
            return Err(invalid_field(
                "content.coverage.skips",
                "skips deve conter exatamente os 6 motivos na ordem canônica",
            ));
        }
        for (entry, expected_reason) in self.skips.iter().zip(SnapshotSkipReason::ALL) {
            if entry.reason != expected_reason
                || entry.reduces_coverage != expected_reason.reduces_coverage()
            {
                return Err(invalid_field(
                    "content.coverage.skips",
                    "ordem de skips ou reduces_coverage incoerente com SnapshotSkipReason::ALL",
                ));
            }
        }
        check_sorted_unique(
            &self.inventoried_files,
            "content.coverage.inventoried_files",
        )?;
        for path in &self.inventoried_files {
            validate_path_for(path, PathKind::File, "content.coverage.inventoried_files[]")?;
        }
        check_sorted_unique(&self.excluded_paths, "content.coverage.excluded_paths")?;
        for path in &self.excluded_paths {
            validate_file_or_directory_path(path, "content.coverage.excluded_paths[]")?;
        }
        Ok(())
    }
}

// Mapeamentos epistêmicos compartilhados entre construtores e `validate()`.

pub(crate) fn component_epistemic_status(origin: SnapshotComponentOrigin) -> EpistemicStatus {
    match origin {
        SnapshotComponentOrigin::DeclaredPackage => EpistemicStatus::Observed,
        SnapshotComponentOrigin::InferredDirectory => EpistemicStatus::Probable,
    }
}

pub(crate) fn role_epistemic_status(
    role: SnapshotRole,
    confidence: SnapshotConfidence,
) -> EpistemicStatus {
    if role == SnapshotRole::Unknown || confidence == SnapshotConfidence::Undetermined {
        EpistemicStatus::Unknown
    } else {
        EpistemicStatus::Probable
    }
}

pub(crate) fn responsibility_epistemic_status(
    confidence: SnapshotConfidence,
    candidates: &[String],
) -> EpistemicStatus {
    if confidence == SnapshotConfidence::Undetermined || candidates.is_empty() {
        EpistemicStatus::Unknown
    } else {
        EpistemicStatus::Probable
    }
}

pub(crate) fn pattern_epistemic_status(state: SnapshotPatternState) -> EpistemicStatus {
    match state {
        SnapshotPatternState::Observed => EpistemicStatus::Observed,
        SnapshotPatternState::Possible => EpistemicStatus::Probable,
        SnapshotPatternState::NotEnoughEvidence => EpistemicStatus::Unknown,
    }
}

pub(crate) fn candidate_epistemic_status(category: SnapshotCandidateCategory) -> EpistemicStatus {
    match category {
        SnapshotCandidateCategory::Ambiguous => EpistemicStatus::Unknown,
        SnapshotCandidateCategory::Direct | SnapshotCandidateCategory::InferredPath => {
            EpistemicStatus::Probable
        }
    }
}

pub(crate) fn integration_epistemic_status(state: SnapshotIntegrationState) -> EpistemicStatus {
    match state {
        SnapshotIntegrationState::Matched | SnapshotIntegrationState::External => {
            EpistemicStatus::Observed
        }
        SnapshotIntegrationState::Probable => EpistemicStatus::Probable,
        SnapshotIntegrationState::Unresolved
        | SnapshotIntegrationState::Ambiguous
        | SnapshotIntegrationState::NeedsReview => EpistemicStatus::Unknown,
    }
}

fn validate_provenance(provenance: &SnapshotProvenance) -> Result<(), SnapshotError> {
    match provenance {
        SnapshotProvenance::Commit {
            commit_oid,
            tree_oid,
            parent_oids,
            local_ref,
        } => {
            check_oid(commit_oid, "provenance.commit_oid")?;
            check_oid(tree_oid, "provenance.tree_oid")?;
            validate_parent_oids(parent_oids)?;
            validate_local_ref(local_ref)?;
        }
        SnapshotProvenance::WorkingTree {
            base_commit_oid,
            base_tree_oid,
            local_ref,
            state,
        } => {
            if let Some(oid) = base_commit_oid {
                check_oid(oid, "provenance.base_commit_oid")?;
            }
            if let Some(oid) = base_tree_oid {
                check_oid(oid, "provenance.base_tree_oid")?;
            }
            validate_local_ref(local_ref)?;
            if let WorkingTreeState::Dirty {
                staged_paths,
                unstaged_paths,
                untracked_paths,
            } = state
            {
                if staged_paths.is_empty()
                    && unstaged_paths.is_empty()
                    && untracked_paths.is_empty()
                {
                    return Err(SnapshotError::InvalidProvenance {
                        reason: "working_tree dirty exige ao menos um caminho em staged, unstaged ou untracked (use clean para árvore limpa)"
                            .to_owned(),
                    });
                }
                for (field, list) in [
                    ("provenance.staged_paths", staged_paths),
                    ("provenance.unstaged_paths", unstaged_paths),
                    ("provenance.untracked_paths", untracked_paths),
                ] {
                    check_sorted_unique(list, field)?;
                    for path in list {
                        validate_path_for(path, PathKind::File, field)?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn normalize_provenance(provenance: SnapshotProvenance) -> SnapshotProvenance {
    fn lower(value: &str) -> String {
        value.to_ascii_lowercase()
    }
    fn norm_paths(mut paths: Vec<String>) -> Vec<String> {
        for path in &mut paths {
            *path = path.replace('\\', "/");
        }
        paths.sort();
        paths.dedup();
        paths
    }
    match provenance {
        SnapshotProvenance::Commit {
            commit_oid,
            tree_oid,
            parent_oids,
            local_ref,
        } => SnapshotProvenance::Commit {
            commit_oid: lower(&commit_oid),
            tree_oid: lower(&tree_oid),
            parent_oids: parent_oids.iter().map(|oid| lower(oid)).collect(),
            local_ref: local_ref.map(|value| value.trim().to_owned()),
        },
        SnapshotProvenance::WorkingTree {
            base_commit_oid,
            base_tree_oid,
            local_ref,
            state,
        } => SnapshotProvenance::WorkingTree {
            base_commit_oid: base_commit_oid.as_deref().map(lower),
            base_tree_oid: base_tree_oid.as_deref().map(lower),
            local_ref: local_ref.map(|value| value.trim().to_owned()),
            state: match state {
                WorkingTreeState::Clean => WorkingTreeState::Clean,
                WorkingTreeState::Dirty {
                    staged_paths,
                    unstaged_paths,
                    untracked_paths,
                } => WorkingTreeState::Dirty {
                    staged_paths: norm_paths(staged_paths),
                    unstaged_paths: norm_paths(unstaged_paths),
                    untracked_paths: norm_paths(untracked_paths),
                },
            },
        },
    }
}

fn provenance_limitation(provenance: &Option<SnapshotProvenance>) -> Option<&'static str> {
    match provenance {
        Some(SnapshotProvenance::WorkingTree { state, .. }) => Some(match state {
            WorkingTreeState::Clean => {
                "proveniência do working tree limpo: conteúdo corresponde à base informada, não necessariamente auditada via objeto Git nesta fase"
            }
            WorkingTreeState::Dirty { .. } => {
                "proveniência de working tree sujo: content inclui alterações ainda não commitadas (staged/unstaged/untracked) e não deve ser atribuído ao último commit"
            }
        }),
        _ => None,
    }
}

fn validate_parent_oids(parent_oids: &[String]) -> Result<(), SnapshotError> {
    let mut seen = BTreeSet::new();
    for oid in parent_oids {
        check_oid(oid, "provenance.parent_oids")?;
        if !seen.insert(oid.as_str()) {
            return Err(SnapshotError::InvalidProvenance {
                reason: format!("OID pai duplicado em parent_oids: {oid}"),
            });
        }
    }
    Ok(())
}

fn check_oid(value: &str, field: &str) -> Result<(), SnapshotError> {
    let valid_len = value.len() == 40 || value.len() == 64;
    let valid_chars = value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if !valid_len || !valid_chars {
        return Err(SnapshotError::InvalidOid {
            field: field.to_owned(),
            value: value.to_owned(),
        });
    }
    Ok(())
}

fn validate_local_ref(local_ref: &Option<String>) -> Result<(), SnapshotError> {
    if let Some(reference) = local_ref
        && (reference.is_empty()
            || reference.trim() != reference
            || reference.chars().any(char::is_whitespace)
            || reference.chars().any(char::is_control))
    {
        return Err(SnapshotError::InvalidProvenance {
            reason: format!("local_ref inválida: `{reference}`"),
        });
    }
    Ok(())
}

fn validate_file_or_directory_path(value: &str, field: &str) -> Result<(), SnapshotError> {
    // A checagem de segmentos de `Directory` aceita qualquer caminho relativo
    // canônico de arquivo ou diretório, incluindo `"."`.
    validate_path_for(value, PathKind::Directory, field)
}

fn check_languages(languages: &[SnapshotLanguage], field: &str) -> Result<(), SnapshotError> {
    check_sorted_unique_by_key(languages, |item| &item.extension, field)?;
    for language in languages {
        if language.extension.is_empty()
            || language.extension.contains(['/', '\\', '.'])
            || language.files == 0
        {
            return Err(invalid_field(
                field,
                "extensão deve ser não vazia sem ponto/barra e files > 0",
            ));
        }
        let expected_analyzer = crate::discovery::candidates::analyzer_for(&language.extension);
        if language.analyzer.as_deref() != expected_analyzer {
            return Err(invalid_field(
                field,
                format!(
                    "analisador {:?} diverge do analisador determinístico {:?} para '{}'",
                    language.analyzer, expected_analyzer, language.extension
                ),
            ));
        }
    }
    Ok(())
}

fn check_cycles(cycles: &[Vec<String>], field: &str) -> Result<(), SnapshotError> {
    check_sorted_unique(cycles, field)?;
    for cycle in cycles {
        if cycle.is_empty() {
            return Err(invalid_field(field, "componente cíclico vazio"));
        }
        check_sorted_unique(cycle, field)?;
        for member in cycle {
            check_nonempty_trimmed(member, field)?;
        }
    }
    Ok(())
}

/// Rejeita chaves fora do conjunto permitido para variantes de enums com tag interna.
///
/// No serde, `deny_unknown_fields` em enums com `tag = "..."` vale para variantes
/// com campos nomeados, mas variantes unitárias (`missing`, `clean`) desserializam
/// via `visit_unit` e descartam silenciosamente chaves extras do mapa. Esta etapa
/// fecha essa lacuna antes de `serde_json::from_value`, sem alterar o formato JSON.
fn ensure_exact_keys_in_tagged_enums(value: &serde_json::Value) -> Result<(), SnapshotError> {
    const CONTRACT_VARIANTS: &[(&str, &[&str])] = &[
        ("missing", &["status"]),
        ("present", &["status", "schema_version"]),
    ];
    const PROVENANCE_VARIANTS: &[(&str, &[&str])] = &[
        (
            "commit",
            &["kind", "commit_oid", "tree_oid", "parent_oids", "local_ref"],
        ),
        (
            "working_tree",
            &[
                "kind",
                "base_commit_oid",
                "base_tree_oid",
                "local_ref",
                "state",
            ],
        ),
    ];
    const WORKING_TREE_STATE_VARIANTS: &[(&str, &[&str])] = &[
        ("clean", &["status"]),
        (
            "dirty",
            &[
                "status",
                "staged_paths",
                "unstaged_paths",
                "untracked_paths",
            ],
        ),
    ];

    if let Some(contract) = value
        .get("content")
        .and_then(serde_json::Value::as_object)
        .and_then(|content| content.get("contract"))
        .and_then(serde_json::Value::as_object)
    {
        check_tagged_object_keys(contract, "status", CONTRACT_VARIANTS, "content.contract")?;
    }

    if let Some(provenance) = value
        .get("provenance")
        .and_then(serde_json::Value::as_object)
    {
        check_tagged_object_keys(provenance, "kind", PROVENANCE_VARIANTS, "provenance")?;
        if let Some(state) = provenance
            .get("state")
            .and_then(serde_json::Value::as_object)
        {
            check_tagged_object_keys(
                state,
                "status",
                WORKING_TREE_STATE_VARIANTS,
                "provenance.state",
            )?;
        }
    }

    Ok(())
}

fn check_tagged_object_keys(
    map: &serde_json::Map<String, serde_json::Value>,
    tag_key: &str,
    variants: &[(&str, &[&str])],
    context: &str,
) -> Result<(), SnapshotError> {
    let Some(tag_value) = map.get(tag_key).and_then(serde_json::Value::as_str) else {
        return Ok(());
    };
    let Some((_, allowed)) = variants.iter().find(|(name, _)| *name == tag_value) else {
        // Variante desconhecida: `serde_json::from_value` produz UnknownOrInvalidField.
        return Ok(());
    };

    let mut unexpected: Vec<&str> = map
        .keys()
        .map(String::as_str)
        .filter(|key| !allowed.contains(key))
        .collect();
    unexpected.sort_unstable();
    if !unexpected.is_empty() {
        return Err(SnapshotError::UnknownOrInvalidField {
            message: format!(
                "campo(s) desconhecido(s) em {context} ({tag_key}={tag_value}): {}",
                unexpected.join(", ")
            ),
        });
    }
    Ok(())
}

fn check_nonempty_trimmed(value: &str, field: &str) -> Result<(), SnapshotError> {
    if value.is_empty()
        || value.trim() != value
        || value.chars().any(char::is_control)
        || value.contains('\\')
    {
        return Err(invalid_field(
            field,
            "texto vazio, com espaço nas extremidades, caractere de controle ou barra invertida",
        ));
    }
    Ok(())
}

fn check_sorted_unique<T: Ord>(items: &[T], field: &str) -> Result<(), SnapshotError> {
    if items.windows(2).all(|pair| pair[0] < pair[1]) {
        Ok(())
    } else {
        Err(invalid_field(
            field,
            "lista deve estar em ordem estritamente crescente e sem duplicatas",
        ))
    }
}

fn check_sorted_unique_by_key<T, K>(
    items: &[T],
    key: impl Fn(&T) -> &K,
    field: &str,
) -> Result<(), SnapshotError>
where
    K: Ord,
{
    if items.windows(2).all(|pair| key(&pair[0]) < key(&pair[1])) {
        Ok(())
    } else {
        Err(invalid_field(
            field,
            "lista deve estar em ordem estritamente crescente da chave e sem duplicatas",
        ))
    }
}

pub(crate) fn invalid_field(field: &str, reason: impl Into<String>) -> SnapshotError {
    SnapshotError::InvalidField {
        field: field.to_owned(),
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests;
