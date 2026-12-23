/// Orquestração da janela: estado, ações via Tauri e escolha do painel ativo.
///
/// Regras de auditoria, classificações e textos explicativos vêm do núcleo.
/// Aqui apenas encaminhamos intenções e mostramos os componentes adequados.

import { invoke } from '@tauri-apps/api/core';
import { ask } from '@tauri-apps/plugin-dialog';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { useCallback, useEffect, useState } from 'react';

import { logFrontendEvent } from './diagnostics.js';
import AiContextPanel from './AiContextPanel.js';
import { contextTargetLabel, copyText } from './aiContextView.js';
import AssistedAnalysisPanel from './AssistedAnalysisPanel.js';
import BuilderWizard from './BuilderWizard.js';
import {
  detectedStatus,
  runModeLabel,
  type DiscoveryReport,
  type ProjectRunStatus,
} from './builderFlow.js';
import CheckupPanel from './CheckupPanel.js';
import { coverageGapLines, nextActionLine } from './checkupView.js';
import {
  ContractPanel,
  DiscoveryPanel,
  GraphPanel,
  HistoryPanel,
} from './DetailPanels.js';
import type { Analysis, AuditReport, RunSummary, UpdateAvailability } from './model.js';
import { reportSummaryPhrase } from './reportView.js';
import {
  auditStatus,
  builderStatus,
  cancelledSelectionStatus,
  contractStatus,
  contextStatus,
  errorStatus,
  graphStatus,
  historyStatus,
  recordStatus,
  selectionStatus,
  updateCancelledStatus,
  updateFoundStatus,
  updateInstalledStatus,
  updateNoneStatus,
  type ActionName,
  type ActionStatus,
} from './status.js';
import ProjectPanel from './ProjectPanel.js';
import { isProjectChange, projectViewReset } from './viewState.js';

type ResultPanel = 'discovery' | 'report' | 'graph' | 'contract' | 'history' | 'assisted';

/// Estado inicial compartilhado pela primeira abertura e pela troca de projeto.
const INITIAL_VIEW = projectViewReset();

export default function App() {
  const [projectPath, setProjectPath] = useState(INITIAL_VIEW.projectPath);
  const [database, setDatabase] = useState('');
  const [report, setReport] = useState<AuditReport | null>(INITIAL_VIEW.report);
  const [discoveryReport, setDiscoveryReport] = useState<DiscoveryReport | null>(
    INITIAL_VIEW.discoveryReport,
  );
  const [analysis, setAnalysis] = useState<Analysis | null>(INITIAL_VIEW.analysis);
  const [contractText, setContractText] = useState<string | null>(INITIAL_VIEW.contractText);
  const [runs, setRuns] = useState<RunSummary[]>(INITIAL_VIEW.runs);
  const [severityFilter, setSeverityFilter] = useState<string>(INITIAL_VIEW.severityFilter);
  const [ruleFilter, setRuleFilter] = useState<string>(INITIAL_VIEW.ruleFilter);
  const [statuses, setStatuses] = useState<ActionStatus[]>(INITIAL_VIEW.statuses);
  const [historyLoaded, setHistoryLoaded] = useState(INITIAL_VIEW.historyLoaded);
  const [busy, setBusy] = useState(false);
  const [detected, setDetected] = useState<ProjectRunStatus | null>(INITIAL_VIEW.detected);
  const [wizardOpen, setWizardOpen] = useState(INITIAL_VIEW.wizardOpen);
  const [availableUpdate, setAvailableUpdate] = useState<UpdateAvailability | null>(null);
  const [pendingUpdate, setPendingUpdate] = useState<Update | null>(null);
  const [activePanel, setActivePanel] = useState<ResultPanel | null>(INITIAL_VIEW.activePanel);
  const [showAllFindings, setShowAllFindings] = useState(INITIAL_VIEW.showAllFindings);
  const [showAllObservations, setShowAllObservations] = useState(
    INITIAL_VIEW.showAllObservations,
  );
  const [aiContext, setAiContext] = useState<{ text: string; target: string } | null>(null);
  const [aiContextCopied, setAiContextCopied] = useState(false);
  const [aiContextBusy, setAiContextBusy] = useState(false);

  useEffect(() => {
    logFrontendEvent('app.mounted');
    const boot = document.getElementById('boot-status');
    if (boot) {
      boot.remove();
    }
  }, []);

  useEffect(() => {
    let ativo = true;
    logFrontendEvent('app.database_load_start');
    invoke<string>('default_database')
      .then((path) => {
        if (ativo) {
          setDatabase(path);
          logFrontendEvent('app.database_load_ok', { path });
        }
      })
      .catch((error) => {
        const message = error instanceof Error ? error.message : String(error);
        logFrontendEvent('app.database_load_error', { message });
        if (ativo) {
          setDatabase('data/auditor.db');
        }
      });
    return () => {
      ativo = false;
    };
  }, []);

  const pushStatus = useCallback(
    (status: ActionStatus) => setStatuses((current) => [status, ...current].slice(0, 5)),
    [],
  );

  /// Remove resultados e mensagens de outro projeto sem apagar a configuração local.
  const clearResults = useCallback(() => {
    setReport(INITIAL_VIEW.report);
    setDiscoveryReport(INITIAL_VIEW.discoveryReport);
    setAnalysis(INITIAL_VIEW.analysis);
    setContractText(INITIAL_VIEW.contractText);
    setRuns(INITIAL_VIEW.runs);
    setSeverityFilter(INITIAL_VIEW.severityFilter);
    setRuleFilter(INITIAL_VIEW.ruleFilter);
    setStatuses(INITIAL_VIEW.statuses);
    setHistoryLoaded(INITIAL_VIEW.historyLoaded);
    setDetected(INITIAL_VIEW.detected);
    setWizardOpen(INITIAL_VIEW.wizardOpen);
    setActivePanel(INITIAL_VIEW.activePanel);
    setShowAllFindings(INITIAL_VIEW.showAllFindings);
    setShowAllObservations(INITIAL_VIEW.showAllObservations);
    setAiContext(null);
    setAiContextCopied(false);
    setAiContextBusy(false);
    setAssistedOpen(false);
  }, []);

  /// Toda mudança de raiz começa do zero, inclusive quando o caminho é digitado.
  const changeProject = (nextPath: string) => {
    if (!isProjectChange(projectPath, nextPath)) {
      return;
    }
    clearResults();
    setProjectPath(nextPath);
  };

  /// Leva o usuário ao painel gerado pela ação, depois da atualização da tela.
  const reveal = (id: string) =>
    requestAnimationFrame(() => {
      document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    });

  const execute = async (action: ActionName, operation: () => Promise<void>) => {
    setBusy(true);
    try {
      await operation();
    } catch (failure) {
      pushStatus(errorStatus(action, failure));
    } finally {
      setBusy(false);
    }
  };

  const refreshHistory = async () => {
    const history = await invoke<RunSummary[]>('history_list', {
      database,
      project: null,
      limit: 50,
    });
    setRuns(history);
    setHistoryLoaded(true);
    pushStatus(historyStatus(history.length));
  };

  /// Consulta o manifesto assinado apenas quando o usuário pede; nada é baixado aqui.
  const checkUpdates = () =>
    execute('update', async () => {
      const update = await check();
      if (!update) {
        setPendingUpdate(null);
        setAvailableUpdate(null);
        pushStatus(updateNoneStatus());
        return;
      }
      setPendingUpdate(update);
      setAvailableUpdate({
        version: update.version,
        notes: update.body ?? null,
        date: update.date ?? null,
      });
      pushStatus(updateFoundStatus(update.version));
      reveal('atualizacao');
    });

  /// O download e a instalação começam somente depois da confirmação nativa.
  const installUpdate = () =>
    execute('update', async () => {
      const update = pendingUpdate ?? (await check());
      if (!update) {
        setPendingUpdate(null);
        setAvailableUpdate(null);
        pushStatus(updateNoneStatus());
        return;
      }
      const approved = await ask(
        `Instalar a versão ${update.version}? O download começa após esta confirmação. No Windows o aplicativo será fechado durante a instalação e não será reaberto automaticamente.`,
        {
          title: 'Confirmar atualização',
          kind: 'info',
          okLabel: 'Instalar',
          cancelLabel: 'Cancelar',
        },
      );
      if (!approved) {
        await update.close();
        setPendingUpdate(null);
        pushStatus(updateCancelledStatus());
        return;
      }
      await update.downloadAndInstall(undefined, { restartAfterInstall: false });
      setPendingUpdate(null);
      setAvailableUpdate(null);
      pushStatus(updateInstalledStatus(update.version));
    });

  const detectProject = () =>
    execute('builder', async () => {
      const mode = await invoke<ProjectRunStatus>('load_project', { path: projectPath });
      setDetected(mode);
      pushStatus(builderStatus(detectedStatus(mode), 'success'));
    });

  const selectProject = () =>
    execute('select', async () => {
      const selected = await invoke<string | null>('select_project_folder');
      if (typeof selected === 'string') {
        changeProject(selected);
        pushStatus(selectionStatus(selected));
      } else {
        pushStatus(cancelledSelectionStatus());
      }
    });

  /// Após a gravação aprovada, a interface passa a mostrar conformidade.
  const refreshAfterSave = async () => {
    const mode = await invoke<ProjectRunStatus>('load_project', { path: projectPath });
    setDetected(mode);
    const result = await invoke<AuditReport>('audit_project', { path: projectPath });
    setReport(result);
    setDiscoveryReport(null);
    setAnalysis(null);
    setSeverityFilter(INITIAL_VIEW.severityFilter);
    setRuleFilter(INITIAL_VIEW.ruleFilter);
    setShowAllFindings(INITIAL_VIEW.showAllFindings);
    setActivePanel('report');
  };

  /// Executa o modo escolhido pelo núcleo; nenhum modo é inferido na interface.
  const runAudit = () =>
    execute('audit', async () => {
      const mode = await invoke<ProjectRunStatus>('load_project', { path: projectPath });
      setDetected(mode);
      if (mode.contract.status === 'missing') {
        const discovery = await invoke<DiscoveryReport>('discover_project', { path: projectPath });
        setDiscoveryReport(discovery);
        setReport(null);
        setAnalysis(null);
        setShowAllObservations(INITIAL_VIEW.showAllObservations);
        setActivePanel('discovery');
        pushStatus(builderStatus(runModeLabel(mode), 'success'));
        reveal('resultado');
        return;
      }
      const result = await invoke<AuditReport>('audit_project', { path: projectPath });
      setReport(result);
      setDiscoveryReport(null);
      setAnalysis(null);
      setSeverityFilter(INITIAL_VIEW.severityFilter);
      setRuleFilter(INITIAL_VIEW.ruleFilter);
      setShowAllFindings(INITIAL_VIEW.showAllFindings);
      setActivePanel('report');
      pushStatus(auditStatus(reportSummaryPhrase(result.summary)));
      reveal('resultado');
    });

  const runCheckup = () =>
    execute('audit', async () => {
      const result = await invoke<AuditReport>('checkup_project', { path: projectPath });
      setReport(result);
      setDiscoveryReport(null);
      setAnalysis(null);
      setSeverityFilter(INITIAL_VIEW.severityFilter);
      setRuleFilter(INITIAL_VIEW.ruleFilter);
      setShowAllFindings(INITIAL_VIEW.showAllFindings);
      setActivePanel('report');
      pushStatus(auditStatus(reportSummaryPhrase(result.summary)));
      reveal('resultado');
    });

  /// Pede ao núcleo o texto de um achado ou do resumo; nada é enviado.
  const openAiContext = (findingId: string | null) =>
    execute('context', async () => {
      setAiContextBusy(true);
      try {
        const text = await invoke<string>('ai_context', {
          path: projectPath,
          finding: findingId,
          checkup: report?.mode === 'checkup',
        });
        setAiContext({ text, target: contextTargetLabel(findingId) });
        setAiContextCopied(false);
        pushStatus(contextStatus(`texto preparado: ${contextTargetLabel(findingId)}`));
      } finally {
        setAiContextBusy(false);
      }
    });

  /// Edição manual do texto antes da cópia não altera o relatório.
  const editAiContext = (text: string) => {
    setAiContext((current) => (current ? { ...current, text } : current));
    setAiContextCopied(false);
  };

  /// Cópia explícita e local; falha da janela vira status, nunca reenvio.
  const copyAiContext = async () => {
    if (aiContext === null) {
      return;
    }
    try {
      await copyText(aiContext.text);
      setAiContextCopied(true);
      pushStatus(contextStatus('texto revisado copiado para a área de transferência'));
    } catch (failure) {
      pushStatus(errorStatus('context', failure));
    }
  };

  const showGraph = () =>
    execute('graph', async () => {
      const result = await invoke<Analysis>('analyze_project', { path: projectPath });
      setAnalysis(result);
      setActivePanel('graph');
      pushStatus(graphStatus(result.modules.length, result.edges.length));
      reveal('resultado');
    });

  const openContract = () =>
    execute('contract', async () => {
      const text = await invoke<string>('read_contract', { path: projectPath });
      setContractText(text);
      setActivePanel('contract');
      pushStatus(contractStatus(text));
      reveal('resultado');
    });

  const recordRun = () =>
    execute('record', async () => {
      const mode = await invoke<ProjectRunStatus>('load_project', { path: projectPath });
      setDetected(mode);
      const checkup = report?.mode === 'checkup';
      await invoke<void>('register_project', { path: projectPath });
      const id = await invoke<number>('history_record', {
        path: projectPath,
        database,
        checkup,
      });
      pushStatus(
        recordStatus(id, checkup ? 'check-up rápido (sem usar contrato)' : runModeLabel(mode)),
      );
      await refreshHistory();
      setActivePanel('history');
      reveal('resultado');
    });

  const [assistedOpen, setAssistedOpen] = useState(false);

  const resultTabs: Array<{ id: ResultPanel; label: string; available: boolean }> = [
    { id: 'discovery', label: 'Descoberta', available: discoveryReport !== null },
    { id: 'report', label: 'Relatório', available: report !== null },
    { id: 'graph', label: 'Mapa', available: analysis !== null },
    { id: 'contract', label: 'Contrato', available: contractText !== null },
    { id: 'history', label: 'Histórico', available: historyLoaded },
    { id: 'assisted', label: 'Análise assistida', available: assistedOpen && !!projectPath },
  ];
  const activeResult = resultTabs.find((tab) => tab.id === activePanel && tab.available) ?? null;
  const gaps = report ? coverageGapLines(report.coverage, report.limitations) : [];

  return (
    <main className="app-shell">
      <header className="cabecalho">
        <div>
          <h1>Vibe Coding Auditor</h1>
          <p className="subtitle">Auditoria local de arquitetura. Nada é automático.</p>
          <p className="detail">Comece com um check-up: o contrato é opcional.</p>
        </div>
        <p className="detail contexto">
          {projectPath ? `Projeto: ${projectPath}` : 'Selecione uma pasta para começar.'}
        </p>
      </header>

      <div className="workspace">
        <ProjectPanel
          projectPath={projectPath}
          database={database}
          busy={busy}
          detected={detected}
          statuses={statuses}
          availableUpdate={availableUpdate}
          onPathChange={changeProject}
          onSelectFolder={selectProject}
          onDetect={detectProject}
          onOpenWizard={() => setWizardOpen(true)}
          onCheckup={runCheckup}
          onAudit={runAudit}
          onGraph={showGraph}
          onContract={openContract}
          onRecord={recordRun}
          onHistory={() =>
            execute('history', async () => {
              await refreshHistory();
              setActivePanel('history');
              reveal('resultado');
            })
          }
          onAssistedAnalysis={() => {
            setAssistedOpen(true);
            setActivePanel('assisted');
            reveal('resultado');
          }}
          onCheckUpdates={checkUpdates}
          onInstallUpdate={installUpdate}
          onDatabaseChange={setDatabase}
        />

        <section className="coluna-conteudo" id="resultado">
          <section className="panel painel-resultado">
            <div className="resultado-toolbar">
              <div>
                <h2>Resultado</h2>
                <p className="detail">
                  {activeResult
                    ? 'Troque de aba para ver outro resultado sem empilhar painéis.'
                    : 'Escolha uma pasta e execute o check-up para ver o resultado aqui.'}
                </p>
              </div>
              {resultTabs.some((tab) => tab.available) && (
                <nav className="result-tabs" aria-label="Resultados disponíveis">
                  {resultTabs
                    .filter((tab) => tab.available)
                    .map((tab) => (
                      <button
                        key={tab.id}
                        type="button"
                        className={`aba${activeResult?.id === tab.id ? ' ativa' : ''}`}
                        onClick={() => setActivePanel(tab.id)}
                      >
                        {tab.label}
                      </button>
                    ))}
                </nav>
              )}
            </div>

            <div className="resultado-corpo">
              {!activeResult && (
                <div className="resultado-vazio">
                  <p className="detail">
                    O resultado começa pelo que foi verificado, pelo que foi encontrado e pelo que
                    precisa de revisão. Detalhes técnicos ficam em seções separadas.
                  </p>
                </div>
              )}

              {activeResult?.id === 'discovery' && discoveryReport && (
                <DiscoveryPanel
                  report={discoveryReport}
                  showAll={showAllObservations}
                  onShowAll={() => setShowAllObservations(true)}
                  onShowLess={() => setShowAllObservations(false)}
                  onOpenWizard={() => setWizardOpen(true)}
                />
              )}

              {activeResult?.id === 'report' && report && (
                <>
                  <CheckupPanel
                    report={report}
                    severityFilter={severityFilter}
                    ruleFilter={ruleFilter}
                    showAllFindings={showAllFindings}
                    onSeverityFilter={setSeverityFilter}
                    onRuleFilter={setRuleFilter}
                    onShowAll={() => setShowAllFindings(true)}
                    onShowLess={() => setShowAllFindings(false)}
                    onCopyContext={openAiContext}
                  />
                  {aiContext && (
                    <AiContextPanel
                      text={aiContext.text}
                      target={aiContext.target}
                      copied={aiContextCopied}
                      busy={aiContextBusy}
                      onTextChange={editAiContext}
                      onCopy={copyAiContext}
                      onClose={() => setAiContext(null)}
                    />
                  )}
                  <p className="proximo-passo">
                    <strong>Próximo passo:</strong>{' '}
                    {nextActionLine(
                       report.mode ?? 'compliance',
                       report.findings.length > 0,
                       gaps.length > 0,
                     )}
                  </p>
                </>
              )}

              {activeResult?.id === 'graph' && analysis && <GraphPanel analysis={analysis} />}

              {activeResult?.id === 'contract' && contractText !== null && (
                <ContractPanel contractText={contractText} />
              )}

              {activeResult?.id === 'history' && historyLoaded && <HistoryPanel runs={runs} />}

              {activeResult?.id === 'assisted' && projectPath && (
                <AssistedAnalysisPanel
                  root={projectPath}
                  onStatus={pushStatus}
                  onManualContext={() => {
                    void openAiContext(null);
                  }}
                />
              )}
            </div>
          </section>
        </section>
      </div>

      {wizardOpen && projectPath && (
        <BuilderWizard
          root={projectPath}
          onStatus={pushStatus}
          onClose={() => setWizardOpen(false)}
          onSaved={refreshAfterSave}
        />
      )}
    </main>
  );
}
