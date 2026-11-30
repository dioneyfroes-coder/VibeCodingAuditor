/// Primeira tela de resultado: explicação antes de números internos.
///
/// Os agrupamentos vêm de `checkupView`, que apenas organiza o que o núcleo
/// classificou. Nenhuma regra é avaliada neste componente.

import {
  CHECKUP_STATUS_LABELS,
  FINDING_GROUP_LABELS,
  checkupHighlights,
  checkupStartItems,
  coverageGapLines,
  coverageScopeNotice,
  explanationLines,
  findingTitle,
  groupFindings,
  technicalLines,
  type FindingGroup,
} from './checkupView.js';
import type { AuditReport, Finding } from './model.js';
import {
  availableRules,
  availableSeverities,
  coverageLabel,
  filterFindings,
  previewItems,
  reportSummaryPhrase,
  ruleLabel,
  type Severity,
} from './reportView.js';
import { skipSummaryLine } from './skipSummary.js';

const SEVERITY_LABELS: Record<Severity, string> = {
  error: 'erro',
  warning: 'aviso',
  info: 'informação',
  needs_review: 'a revisar',
};

const GROUP_ORDER: FindingGroup[] = ['found', 'attention', 'review', 'info'];

interface CheckupPanelProps {
  report: AuditReport;
  severityFilter: string;
  ruleFilter: string;
  showAllFindings: boolean;
  onSeverityFilter: (value: string) => void;
  onRuleFilter: (value: string) => void;
  onShowAll: () => void;
  onShowLess: () => void;
  onCopyContext?: (id: string | null) => void;
}

function FindingCard({
  finding,
  onCopyContext,
}: {
  finding: Finding;
  onCopyContext?: (id: string) => void;
}) {
  const lines = explanationLines(finding.explanation, finding.message);
  return (
    <li className="achado-cartao">
      <div className="achado-cabecalho">
        <span className={`badge severidade-${finding.severity}`}>
          {SEVERITY_LABELS[finding.severity]}
        </span>
        <strong>{findingTitle(finding)}</strong>
      </div>
      <div className="achado-explicacao">
        {lines.map((line) => (
          <p className="detail" key={line.label}>
            <strong>{line.label}:</strong> {line.text}
          </p>
        ))}
      </div>
      <details className="detalhe-bloco">
        <summary>Detalhes técnicos</summary>
        {technicalLines(finding).map((line) => (
          <p className="detail" key={line.label}>
            <strong>{line.label}:</strong> {line.text}
          </p>
        ))}
      </details>
      {onCopyContext && (
        <button type="button" className="secundario" onClick={() => onCopyContext(finding.id)}>
          Copiar contexto deste achado
        </button>
      )}
    </li>
  );
}

export default function CheckupPanel({
  report,
  severityFilter,
  ruleFilter,
  showAllFindings,
  onSeverityFilter,
  onRuleFilter,
  onShowAll,
  onShowLess,
  onCopyContext,
}: CheckupPanelProps) {
  const severities = availableSeverities(report.findings);
  const rules = availableRules(report.findings);
  const visibleFindings = filterFindings(report.findings, severityFilter, ruleFilter);
  const preview = previewItems(visibleFindings, showAllFindings, 5);
  const grouped = groupFindings(preview.visible);
  const startItems = checkupStartItems(report.findings);
  const gaps = coverageGapLines(report.coverage, report.limitations);
  const coverageNotice = coverageScopeNotice(report.coverage);
  const severitiesLabel = severities.length === 1 ? 'severidade' : 'severidades';
  const rulesLabel = rules.length === 1 ? 'tipo' : 'tipos';
  const modeDescription = report.mode === 'checkup'
    ? 'Check-up rápido: verificações observáveis, sem usar um contrato aprovado. O projeto não foi alterado.'
    : 'Análise com as regras do contrato aprovado. O projeto não foi alterado.';

  return (
    <div id="painel-relatorio">
      <h2>Resultado: {report.project}</h2>
      <p className="detail">{modeDescription}</p>
      <p className="summary">{reportSummaryPhrase(report.summary)}</p>

      {onCopyContext && (
        <button type="button" className="secundario" onClick={() => onCopyContext(null)}>
          Copiar contexto do resumo
        </button>
      )}

      {coverageNotice && (
        <p className="checkup-aviso-cobertura" role="note">
          {coverageNotice}
        </p>
      )}

      {report.checkup && (
        <details className="detalhe-bloco">
          <summary>Verificações do check-up</summary>
          {report.checkup.observations && report.checkup.observations.length > 0 && (
            <>
              <p className="detail"><strong>O que foi identificado</strong></p>
              <ul className="detail">
                {report.checkup.observations.map((obs, i) => (
                  <li key={`obs-${i}`}>{obs}</li>
                ))}
              </ul>
            </>
          )}
          <ul className="detail">
            {report.checkup.checks.map((check) => (
              <li key={check.id}>
                <strong>{check.label}</strong> — {CHECKUP_STATUS_LABELS[check.status]} —{' '}
                {check.finding_count} {check.finding_count === 1 ? 'achado' : 'achados'}
                <p className="detail">{check.detail}</p>
              </li>
            ))}
          </ul>
        </details>
      )}

      <ul className="checkup-indicadores">
        {checkupHighlights(report.summary, report.coverage, report.limitations).map((item) => (
          <li key={item.label}>
            <span className="checkup-indicador-valor">{item.value}</span>
            <span className="detail">{item.label}</span>
          </li>
        ))}
      </ul>

      {startItems.length > 0 && (
        <section className="checkup-comeco">
          <h3>Por onde começar</h3>
          <p className="detail">
            Primeiros itens na ordem da classificação recebida do núcleo. Isso não é uma nota
            de prioridade nem uma conclusão sobre o projeto.
          </p>
          <ol>
            {startItems.map((finding) => {
              const lines = explanationLines(finding.explanation, finding.message);
              return (
                <li key={`comeco-${finding.id}`}>
                  <strong>{findingTitle(finding)}</strong>
                  <p className="detail">{lines[1]?.text ?? lines[0].text}</p>
                </li>
              );
            })}
          </ol>
        </section>
      )}

      <details className="detalhe-bloco">
        <summary>Números e cobertura da análise</summary>
        <p className="detail">
          {report.summary.files_included} arquivos incluídos · {report.summary.modules} módulos ·{' '}
          {report.summary.packages} pacotes · {report.summary.edges} ligações
        </p>
        <p className="detail">{coverageLabel(report.coverage)}</p>
        {report.skip_summary.total > 0 && (
          <ul className="detail">
            {report.skip_summary.reasons.map((reason) => (
              <li key={reason.reason}>{skipSummaryLine(reason)}</li>
            ))}
          </ul>
        )}
      </details>

      <div className="filters">
        <label>
          Severidade ({severities.length} {severitiesLabel})
          <select value={severityFilter} onChange={(event) => onSeverityFilter(event.target.value)}>
            <option value="all">todas</option>
            {severities.map((severity) => (
              <option key={severity} value={severity}>
                {SEVERITY_LABELS[severity]}
              </option>
            ))}
          </select>
        </label>
        <label>
          Tipo de problema ({rules.length} {rulesLabel})
          <select value={ruleFilter} onChange={(event) => onRuleFilter(event.target.value)}>
            <option value="all">todos</option>
            {rules.map((rule) => (
              <option key={rule} value={rule}>
                {ruleLabel(rule)}
              </option>
            ))}
          </select>
        </label>
      </div>

      {visibleFindings.length === 0 ? (
        <p>Nada a mostrar com estes filtros.</p>
      ) : (
        <>
          {GROUP_ORDER.map((group) =>
            grouped[group].length > 0 ? (
              <section className="achado-grupo" key={group} aria-label={FINDING_GROUP_LABELS[group]}>
                <h3>{FINDING_GROUP_LABELS[group]}</h3>
                <ul className="findings">
                  {grouped[group].map((finding) => (
                    <FindingCard
                      key={finding.id}
                      finding={finding}
                      onCopyContext={onCopyContext}
                    />
                  ))}
                </ul>
              </section>
            ) : null,
          )}
          {preview.hidden > 0 && (
            <button type="button" className="secundario" onClick={onShowAll}>
              Ver mais {preview.hidden} problemas
            </button>
          )}
          {showAllFindings && visibleFindings.length > 5 && (
            <button type="button" className="secundario" onClick={onShowLess}>
              Mostrar menos
            </button>
          )}
        </>
      )}

      {gaps.length > 0 && (
        <details className="detalhe-bloco">
          <summary>O que este resultado não cobre ({gaps.length})</summary>
          <ul className="detail">
            {gaps.map((gap) => (
              <li key={gap}>{gap}</li>
            ))}
          </ul>
        </details>
      )}
    </div>
  );
}
