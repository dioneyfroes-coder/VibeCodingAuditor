/// Painéis de detalhes demonstrados depois do primeiro check-up.
///
/// Cada painel mostra apenas o que o núcleo devolveu. O mapa usa as cores da
/// classificação recebida e o histórico compara somente contagens registradas.

import { observationLines, type DiscoveryReport } from './builderFlow.js';
import { historyChangeLines } from './checkupView.js';
import type { Analysis, DependencyKind, RunSummary } from './model.js';
import { coverageLabel, dependencyListLabel, historyRunLine } from './reportView.js';

const EDGE_COLORS: Record<DependencyKind, string> = {
  allowed: '#57d38c',
  forbidden: '#ff7b7b',
  unresolved: '#f2c35c',
};

const GRAPH_WIDTH = 440;
const GRAPH_HEIGHT = 320;
const OBSERVATION_PREVIEW_LIMIT = 6;

/// Posição determinística de um nó, derivada apenas da ordem dos nomes.
function nodePosition(index: number, total: number): { x: number; y: number } {
  const angle = (2 * Math.PI * index) / Math.max(total, 1) - Math.PI / 2;
  return {
    x: GRAPH_WIDTH / 2 + 150 * Math.cos(angle),
    y: GRAPH_HEIGHT / 2 + 105 * Math.sin(angle),
  };
}

interface DiscoveryPanelProps {
  report: DiscoveryReport;
  showAll: boolean;
  onShowAll: () => void;
  onShowLess: () => void;
  onOpenWizard: () => void;
}

export function DiscoveryPanel({
  report,
  showAll,
  onShowAll,
  onShowLess,
  onOpenWizard,
}: DiscoveryPanelProps) {
  const allObservations = observationLines(report, 50);
  const visible = showAll
    ? allObservations
    : allObservations.slice(0, OBSERVATION_PREVIEW_LIMIT);
  const hidden = allObservations.length - visible.length;

  return (
    <div id="painel-descoberta">
      <h2>O que foi encontrado</h2>
      <p className="detail">
        Sem <code>auditor.toml</code>, o programa apenas observa a estrutura. Nenhuma
        dependência foi aprovada e nada foi comparado com regras.
      </p>
      {visible.length === 0 ? (
        <p>Nada a observar nesta pasta.</p>
      ) : (
        <ul className="observacoes">
          {visible.map((line, index) => (
            <li key={`${index}-${line}`}>{line}</li>
          ))}
        </ul>
      )}
      {hidden > 0 && (
        <button type="button" className="secundario" onClick={onShowAll}>
          Ver mais {hidden} observações
        </button>
      )}
      {showAll && visible.length > OBSERVATION_PREVIEW_LIMIT && (
        <button type="button" className="secundario" onClick={onShowLess}>
          Mostrar menos
        </button>
      )}
      <p className="detail">
        Próximo passo opcional: definir a arquitetura com o assistente. Nada é gravado sem
        prévia, diff e confirmação separada.
      </p>
      <button type="button" className="primario" onClick={onOpenWizard}>
        Definir arquitetura com o assistente
      </button>
    </div>
  );
}

export function GraphPanel({ analysis }: { analysis: Analysis }) {
  const graphNodes = Array.from(
    new Set([...analysis.modules, ...analysis.edges.map((edge) => edge.to)]),
  ).sort();
  const nodeIndexOf = (name: string) => graphNodes.indexOf(name);

  return (
    <div id="painel-grafo">
      <h2>Mapa de módulos</h2>
      <p className="detail">{coverageLabel(analysis.coverage)}</p>
      <ul className="legenda">
        <li>
          <span className="linha-legenda" style={{ background: EDGE_COLORS.allowed }} /> permitida
        </li>
        <li>
          <span className="linha-legenda" style={{ background: EDGE_COLORS.forbidden }} /> bloqueada
        </li>
        <li>
          <span className="linha-legenda" style={{ background: EDGE_COLORS.unresolved }} /> não
          identificada
        </li>
      </ul>
      {graphNodes.length === 0 ? (
        <p>Nenhum módulo declarado no contrato.</p>
      ) : (
        <>
          <svg
            className="graph"
            viewBox={`0 0 ${GRAPH_WIDTH} ${GRAPH_HEIGHT}`}
            role="img"
            aria-label="Grafo de dependências entre módulos"
          >
            <defs>
              <marker
                id="seta"
                markerWidth="8"
                markerHeight="8"
                refX="7"
                refY="4"
                orient="auto"
              >
                <path d="M0,0 L8,4 L0,8 Z" fill="#9fb0c9" />
              </marker>
            </defs>
            {analysis.edges.map((edge) => {
              const source = nodePosition(nodeIndexOf(edge.from), graphNodes.length);
              const target = nodePosition(nodeIndexOf(edge.to), graphNodes.length);
              return (
                <line
                  key={`${edge.from}-${edge.to}-${edge.path}-${edge.line ?? 0}`}
                  x1={source.x}
                  y1={source.y}
                  x2={target.x}
                  y2={target.y}
                  stroke={EDGE_COLORS[edge.kind]}
                  strokeWidth="2"
                  markerEnd="url(#seta)"
                />
              );
            })}
            {graphNodes.map((node, index) => {
              const position = nodePosition(index, graphNodes.length);
              const declared = analysis.modules.includes(node);
              return (
                <g key={node}>
                  <circle
                    cx={position.x}
                    cy={position.y}
                    r="20"
                    fill={declared ? '#1d3557' : '#3a2028'}
                    stroke={declared ? '#7cc4ff' : '#ff7b7b'}
                    strokeDasharray={declared ? undefined : '4 3'}
                  />
                  <text
                    x={position.x}
                    y={position.y + 4}
                    textAnchor="middle"
                    fontSize="11"
                    fill="#e6edf7"
                  >
                    {node}
                  </text>
                </g>
              );
            })}
          </svg>
          <details className="detalhe-bloco">
            <summary>Ver as {analysis.edges.length} ligações</summary>
            <p className="detail">{dependencyListLabel(analysis.edges)}</p>
          </details>
          <p className="detail">Pontos tracejados ficam fora do contrato.</p>
          {analysis.limitations.length > 0 && (
            <details className="detalhe-bloco">
              <summary>O que este mapa não cobre ({analysis.limitations.length})</summary>
              <ul className="detail">
                {analysis.limitations.map((limitation) => (
                  <li key={limitation}>{limitation}</li>
                ))}
              </ul>
            </details>
          )}
        </>
      )}
    </div>
  );
}

export function ContractPanel({ contractText }: { contractText: string }) {
  return (
    <div id="painel-contrato">
      <h2>Contrato do projeto</h2>
      <p className="detail">Somente leitura; a interface não altera este arquivo.</p>
      <pre className="contrato">{contractText}</pre>
    </div>
  );
}

export function HistoryPanel({ runs }: { runs: RunSummary[] }) {
  return (
    <div id="painel-historico">
      <h2>Histórico local</h2>
      {runs.length === 0 ? (
        <p className="detail">Nenhuma execução registrada neste banco.</p>
      ) : (
        <ol className="historico">
          {runs.map((run, index) => (
            <li key={run.id}>
              <span>{historyRunLine(run.id, run)}</span>
              {runs[index + 1] && (
                <ul className="detail mudanca-contagens">
                  {historyChangeLines(runs[index + 1].summary, run.summary).map((line) => (
                    <li key={line}>{line}</li>
                  ))}
                </ul>
              )}
            </li>
          ))}
        </ol>
      )}
    </div>
  );
}
