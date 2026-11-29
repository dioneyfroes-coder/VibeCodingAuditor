/// Modelo de apresentação do primeiro resultado da interface.
///
/// Todas as classificações vêm do núcleo. Aqui apenas agrupamos, rotulamos e
/// ordenamos para leitura; não há pontuação, prioridade de negócio nem regra nova.

import type { AnalysisCoverage, CheckupStatus, Finding } from './model.js';
import {
  ruleLabel,
  type CountSummary,
  type FindingExplanation,
  type Severity,
} from './reportView.js';

/// Seções usadas na lista de achados, em ordem fixa de leitura.
export type FindingGroup = 'found' | 'attention' | 'review' | 'info';

export const FINDING_GROUP_LABELS: Record<FindingGroup, string> = {
  found: 'Encontramos',
  attention: 'Precisa de atenção',
  review: 'Não conseguimos verificar',
  info: 'Informações',
};

/// Tradução dos status emitidos pelo núcleo, sem reavaliar a verificação.
export const CHECKUP_STATUS_LABELS: Record<CheckupStatus, string> = {
  no_findings: 'não encontrou',
  needs_review: 'precisa de revisão',
  not_verified: 'não conseguiu verificar',
};

const GROUP_ORDER: FindingGroup[] = ['found', 'attention', 'review', 'info'];

export interface LabeledLine {
  label: string;
  text: string;
}

export interface CheckupHighlight {
  label: string;
  value: string;
}

/// Traduz a severidade recebida para uma seção, sem reavaliar o achado.
export function groupForSeverity(severity: Severity): FindingGroup {
  switch (severity) {
    case 'error':
      return 'found';
    case 'warning':
      return 'attention';
    case 'needs_review':
      return 'review';
    case 'info':
      return 'info';
  }
}

/// Agrupa mantendo a ordem em que o núcleo emitiu cada achado.
export function groupFindings<T extends { severity: Severity }>(
  findings: T[],
): Record<FindingGroup, T[]> {
  const groups: Record<FindingGroup, T[]> = {
    found: [],
    attention: [],
    review: [],
    info: [],
  };
  findings.forEach((finding) => groups[groupForSeverity(finding.severity)].push(finding));
  return groups;
}

/// Indicadores pedidos para o primeiro resumo, sem transformar contagens em nota.
export function checkupHighlights(
  summary: CountSummary,
  coverage: AnalysisCoverage,
  limitations: string[],
): CheckupHighlight[] {
  const notAnalyzed = `${coverage.code_files_not_analyzed} ${
    coverage.code_files_not_analyzed === 1 ? 'arquivo' : 'arquivos'
  }`;
  const limitationNote = limitations.length > 0
    ? `; ${limitations.length} ${limitations.length === 1 ? 'limitação' : 'limitações'}`
    : '';
  return [
    {
      label: 'Verificado',
      value: `${coverage.code_files_analyzed} de ${coverage.code_files_included} arquivos`,
    },
    { label: 'Problemas comprovados', value: `${summary.errors}` },
    { label: 'Pontos de atenção', value: `${summary.warnings}` },
    { label: 'Em revisão humana', value: `${summary.needs_review}` },
    { label: 'Não analisado', value: `${notAnalyzed}${limitationNote}` },
  ];
}

/// Primeiros itens para leitura: classificação do núcleo e ordem original.
///
/// Não é uma lista de prioridade de negócio. Nenhuma nota ou confiança é criada.
export function checkupStartItems<T extends { severity: Severity }>(
  findings: T[],
  limit = 3,
): T[] {
  return findings
    .map((finding, index) => ({ finding, index }))
    .sort(
      (left, right) =>
        GROUP_ORDER.indexOf(groupForSeverity(left.finding.severity)) -
          GROUP_ORDER.indexOf(groupForSeverity(right.finding.severity)) ||
        left.index - right.index,
    )
    .slice(0, limit)
    .map((entry) => entry.finding);
}

/// Título em linguagem comum quando o núcleo forneceu explicação.
export function findingTitle(finding: Pick<Finding, 'title' | 'explanation'>): string {
  return finding.explanation?.plain_title ?? finding.title;
}

/// Explicação primeiro; o título técnico continua disponível nos detalhes.
export function explanationLines(
  explanation: FindingExplanation | undefined,
  fallbackMessage: string,
): LabeledLine[] {
  if (!explanation) {
    return [{ label: 'O que foi visto', text: fallbackMessage }];
  }
  return [
    { label: 'O que foi visto', text: explanation.observed },
    { label: 'O que isso significa', text: explanation.meaning },
    { label: 'Por que importa', text: explanation.why_it_matters },
    { label: 'Próximos passos', text: explanation.next_steps.join(' ') },
    { label: 'Revise antes de mudar', text: explanation.review_before_changing },
    { label: 'Escopo', text: explanation.scope },
  ];
}

/// Evidência, local e identificadores ficam em uma seção separada.
export function technicalLines(finding: Finding): LabeledLine[] {
  const line = finding.line_start === null
    ? finding.path
    : `${finding.path}, linha ${finding.line_start}${
        finding.line_end === null || finding.line_end === finding.line_start
          ? ''
          : `–${finding.line_end}`
      }`;
  const lines: LabeledLine[] = [
    { label: 'Onde', text: line },
    { label: 'Regra', text: ruleLabel(finding.rule_id) },
  ];
  if (finding.evidence) {
    lines.push({ label: 'Evidência', text: finding.evidence });
  }
  lines.push(
    { label: 'O que era esperado', text: finding.expected },
    { label: 'Sugestão do núcleo', text: finding.suggestion },
    { label: 'Referência', text: finding.id },
  );
  return lines;
}

/// Aviso de escopo derivado somente da cobertura recebida.
///
/// Não é achado nem nota: impede que "nenhum problema encontrado" seja lido
/// como exame de todo o projeto quando parte do código ficou fora da análise.
export function coverageScopeNotice(coverage: AnalysisCoverage): string | null {
  if (!coverage.partial && coverage.code_files_not_analyzed === 0) {
    return null;
  }
  return 'Cobertura parcial: nem todo o código foi analisado. "Nenhum problema encontrado" vale somente para os arquivos analisados.';
}

/// Lacunas de cobertura e limitações recebidas do núcleo, sem inferência.
export function coverageGapLines(coverage: AnalysisCoverage, limitations: string[]): string[] {
  const gaps: string[] = [];
  if (coverage.code_files_not_analyzed > 0) {
    gaps.push(
      `${coverage.code_files_not_analyzed} ${
        coverage.code_files_not_analyzed === 1 ? 'arquivo não analisado' : 'arquivos não analisados'
      }.`,
    );
  }
  coverage.unsupported_code_extensions.forEach((item) => {
    gaps.push(
      `.${item.extension}: ${item.files} ${
        item.files === 1 ? 'arquivo' : 'arquivos'
      } sem analisador.`,
    );
  });
  limitations.forEach((limitation) => gaps.push(limitation));
  return gaps;
}

/// Próxima ação textual, escolhida apenas pelo modo e pelos dados presentes.
export function nextActionLine(
  mode: 'checkup' | 'discovery' | 'compliance',
  hasFindings: boolean,
  hasGaps: boolean,
): string {
  if (mode === 'checkup') {
    const base = hasFindings
      ? 'Abra um item, leia o que ele significa e decida se o ciclo precisa mudar.'
      : 'Nenhum ciclo foi encontrado nas relações analisadas; isto não prova que o projeto não tem outros problemas.';
    return hasGaps ? `${base} Verifique também o que não pôde ser analisado.` : base;
  }
  const base = mode === 'discovery'
    ? 'Faça o check-up sem contrato; depois decida se quer definir a arquitetura.'
    : hasFindings
      ? 'Abra um item, leia o que ele significa e só depois veja os detalhes técnicos.'
      : 'Não há achados para abrir. Registre a execução para comparar mais tarde.';
  return hasGaps ? `${base} Verifique também o que não pôde ser analisado.` : base;
}

/// Comparação de contagens entre execuções já gravadas; nunca compara identidades.
export function historyChangeLines(previous: CountSummary, current: CountSummary): string[] {
  const dimensions: Array<{ key: keyof CountSummary; label: string }> = [
    { key: 'findings', label: 'Achados' },
    { key: 'errors', label: 'Problemas comprovados' },
    { key: 'needs_review', label: 'Em revisão humana' },
    { key: 'warnings', label: 'Pontos de atenção' },
  ];
  const changes = dimensions
    .map(({ key, label }) => {
      const delta = current[key] - previous[key];
      return delta === 0
        ? null
        : `${label}: ${previous[key]} → ${current[key]} (${delta > 0 ? '+' : ''}${delta})`;
    })
    .filter((line): line is string => line !== null);
  return changes.length > 0 ? changes : ['Sem mudança nas contagens.'];
}
