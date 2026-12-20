/// Painéis de detalhes demonstrados depois do primeiro check-up.
///
/// Cada painel mostra apenas o que o núcleo devolveu. O mapa usa as cores da
/// classificação recebida e o histórico compara somente contagens registradas.

import {
  discoveryComponentLines,
  discoveryConnectionLines,
  discoveryProjectKind,
  discoveryStatusGroups,
  observationLines,
  type DiscoveryReport,
} from './builderFlow.js';
import { historyChangeLines } from './checkupView.js';
import type { Analysis, DependencyEdge, DependencyKind, RunSummary } from './model.js';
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
  const components = report.candidates.component_topology?.components ?? [];
  const parts = discoveryComponentLines(report, 50);
  const connections = discoveryConnectionLines(report, 50);
  const status = discoveryStatusGroups(report);
  const initialItems = showAll ? 50 : OBSERVATION_PREVIEW_LIMIT;
  const confirmed = status.confirmed.slice(0, initialItems);
  const hypotheses = status.hypotheses.slice(0, initialItems);
  const hiddenParts = Math.max(parts.length - initialItems, 0);
  const hiddenConnections = Math.max(connections.length - initialItems, 0);
  const hiddenStatus = Math.max(
    status.confirmed.length + status.hypotheses.length - confirmed.length - hypotheses.length,
    0,
  );
  const hasMoreContent =
    allObservations.length > OBSERVATION_PREVIEW_LIMIT ||
    parts.length > OBSERVATION_PREVIEW_LIMIT ||
    connections.length > OBSERVATION_PREVIEW_LIMIT ||
    status.confirmed.length + status.hypotheses.length > OBSERVATION_PREVIEW_LIMIT;

  const renderList = (items: string[], emptyText: string, id: string) =>
    items.length === 0 ? (
      <p>{emptyText}</p>
    ) : (
      <ul className="observacoes" id={id}>
        {items.map((line, index) => (
          <li key={`${id}-${index}-${line}`}>{line}</li>
        ))}
      </ul>
    );

  return (
    <div id="painel-descoberta">
      <h2>O que encontramos</h2>
      <p className="detail">
        Sem <code>auditor.toml</code>, o programa apenas observa a estrutura. Nenhuma
        dependência foi aprovada e nada foi comparado com regras.
      </p>

      <section className="descoberta-secao" aria-labelledby="descoberta-tipo">
        <h3 id="descoberta-tipo">Que tipo de projeto parece ser</h3>
        <p>{discoveryProjectKind(report)}</p>
      </section>

      <section className="descoberta-secao" aria-labelledby="descoberta-partes">
        <h3 id="descoberta-partes">Partes principais encontradas</h3>
        {renderList(parts, 'Nenhuma parte principal identificada com segurança.', 'descoberta-lista-partes')}
        {components.map((component) => (
          <details key={component.id} className="descoberta-detalhes">
            <summary>Evidências de {component.name}</summary>
            {component.directory_responsibilities && component.directory_responsibilities.length > 0 && (
              <ul className="observacoes">
                {component.directory_responsibilities.map((responsibility, index) => (
                  <li key={`${component.id}-responsabilidade-${index}`}>
                    {responsibility.path}: {responsibility.candidates.join(', ')} —{' '}
                    {responsibility.confidence_detail}
                  </li>
                ))}
              </ul>
            )}
            {(component.ecosystem_signals?.length ?? 0) > 0 && (
              <ul className="observacoes">
                {(component.ecosystem_signals ?? []).map((signal, index) => (
                  <li key={`${component.id}-sinal-${index}`}>
                    Sinal técnico: {signal.name} ({signal.kind})
                  </li>
                ))}
              </ul>
            )}
            <ul className="observacoes">
              {component.evidence.map((line, index) => (
                <li key={`${component.id}-evidencia-${index}`}>{line}</li>
              ))}
              {component.limitations.map((line, index) => (
                <li key={`${component.id}-limitacao-${index}`}>{line}</li>
              ))}
            </ul>
          </details>
        ))}
      </section>

      <section className="descoberta-secao" aria-labelledby="descoberta-conexoes">
        <h3 id="descoberta-conexoes">Como as partes parecem se comunicar</h3>
        {renderList(
          connections,
          'Não foi possível observar uma conexão entre partes com a evidência disponível.',
          'descoberta-lista-conexoes',
        )}
      </section>

      <section className="descoberta-secao" aria-labelledby="descoberta-estado">
        <h3 id="descoberta-estado">Confirmado e ainda hipótese</h3>
        <h4>Encontrado com evidência mais forte</h4>
        {renderList(confirmed, 'Nada confirmado com a evidência disponível.', 'descoberta-lista-confirmado')}
        <h4>Ainda precisa de revisão</h4>
        {renderList(hypotheses, 'Nenhuma hipótese pendente registrada.', 'descoberta-lista-hipoteses')}
      </section>

      <section className="descoberta-secao" aria-labelledby="descoberta-tecnico">
        <h3 id="descoberta-tecnico">Detalhes técnicos</h3>
        {renderList(visible, 'Nada a observar nesta pasta.', 'descoberta-lista-tecnica')}
        {!showAll && (hidden > 0 || hiddenParts > 0 || hiddenConnections > 0 || hiddenStatus > 0) && (
          <button type="button" className="secundario" onClick={onShowAll}>
            Ver mais observações
          </button>
        )}
        {showAll && hasMoreContent && (
          <button type="button" className="secundario" onClick={onShowLess}>
            Mostrar menos
          </button>
        )}
      </section>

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
  /// Origens e destinos entram no mapa: uma aresta vinda de arquivo não pode
  /// começar em um índice inexistente e parecer uma bolha isolada.
  const graphNodes = Array.from(
    new Set([
      ...analysis.modules,
      ...analysis.edges.flatMap((edge) => [edge.from, edge.to]),
    ]),
  ).sort();
  const nodeIndexOf = (name: string) => graphNodes.indexOf(name);
  const connectedNodes = new Set(
    analysis.edges.flatMap((edge) => [edge.from, edge.to]),
  );
  const isolatedNodes = graphNodes.filter((node) => !connectedNodes.has(node));
  /// Várias evidências da mesma relação viram uma única linha; a lista completa
  /// continua disponível abaixo do mapa.
  const drawnEdges = Array.from(
    new Map<string, DependencyEdge>(
      analysis.edges.map((edge) => [
        `${edge.from}\u0000${edge.to}\u0000${edge.kind}`,
        edge,
      ]),
    ).values(),
  );
  const shortLabel = (node: string) => {
    const parts = node.split(/[\\/]/);
    return parts[parts.length - 1];
  };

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
            {drawnEdges.map((edge) => {
              const source = nodePosition(nodeIndexOf(edge.from), graphNodes.length);
              const target = nodePosition(nodeIndexOf(edge.to), graphNodes.length);
              return (
                <line
                  key={`${edge.from}-${edge.to}-${edge.kind}`}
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
              const label = shortLabel(node);
              return (
                <g key={node}>
                  <title>{node}</title>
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
                    fontSize={label.length > 18 ? 9 : 11}
                    fill="#e6edf7"
                  >
                    {label}
                  </text>
                </g>
              );
            })}
          </svg>
          <details className="detalhe-bloco">
            <summary>
              Ver as {analysis.edges.length} ligações ({drawnEdges.length} no mapa)
            </summary>
            <p className="detail">{dependencyListLabel(analysis.edges)}</p>
          </details>
          <p className="detail">Pontos tracejados ficam fora do contrato.</p>
          {isolatedNodes.length > 0 && (
            <p className="detail" id="grafo-sem-ligacao">
              Sem ligação observada: {isolatedNodes.join(', ')}.
            </p>
          )}
          <p className="detail">
            Ligações entre processos ficam na descoberta; este mapa mostra apenas dependências
            estáticas observadas.
          </p>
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
