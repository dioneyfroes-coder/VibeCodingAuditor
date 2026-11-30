/// Formatos de dados consumidos pela interface.
///
/// Nenhuma regra de auditoria é avaliada aqui: estes tipos apenas descrevem o
/// que o núcleo serializou e o que a interface precisa mostrar.

import type { FindingExplanation } from './reportView.js';
import type { SkipReasonSummary } from './skipSummary.js';

export type Severity = 'error' | 'warning' | 'info' | 'needs_review';
export type DependencyKind = 'allowed' | 'forbidden' | 'unresolved';
export type ExecutionModeName = 'checkup' | 'discovery' | 'compliance';
export type CheckupStatus = 'no_findings' | 'needs_review' | 'not_verified';

/// Resultado de uma verificação já classificada pelo núcleo no check-up.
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

/// Estado do contrato serializado pelo núcleo.
export type ContractStatus =
  | { status: 'missing' }
  | { status: 'present'; schema_version: number };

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

export interface UnsupportedCodeExtension {
  extension: string;
  files: number;
}

export interface AnalysisCoverage {
  code_files_included: number;
  code_files_analyzed: number;
  code_files_not_analyzed: number;
  unsupported_code_extensions: UnsupportedCodeExtension[];
  partial: boolean;
}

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

export interface AuditReport {
  project: string;
  schema_version: number;
  report_schema_version?: number;
  summary: ReportSummary;
  skip_summary: SkipReasonSummary;
  findings: Finding[];
  limitations: string[];
  coverage: AnalysisCoverage;
  mode?: ExecutionModeName;
  contract?: ContractStatus;
  checkup?: CheckupSection;
}

export interface DependencyEdge {
  from: string;
  to: string;
  kind: DependencyKind;
  path: string;
  line: number | null;
  evidence: string | null;
  detail: string;
}

export interface Analysis {
  modules: string[];
  edges: DependencyEdge[];
  limitations: string[];
  coverage: AnalysisCoverage;
}

export interface RunSummary {
  id: number;
  recorded_at: string;
  project_name: string;
  project_root: string;
  summary: ReportSummary;
  execution_mode: ExecutionModeName;
  contract_identity: string | null;
}

/// Dados do manifesto assinados pelo núcleo e mostrados antes da decisão.
export interface UpdateAvailability {
  version: string;
  notes: string | null;
  date: string | null;
}
