/// Seleção de projeto, ações explícitas e feedback da interface.
///
/// Nenhuma ação acontece aqui: o componente apenas encaminha a intenção do
/// usuário para o `App`, que chama o núcleo via Tauri.

import type { ProjectRunStatus } from './builderFlow.js';
import type { UpdateAvailability } from './model.js';
import { statusKindLabel, statusLine, type ActionStatus } from './status.js';

interface ProjectPanelProps {
  projectPath: string;
  database: string;
  busy: boolean;
  detected: ProjectRunStatus | null;
  statuses: ActionStatus[];
  availableUpdate: UpdateAvailability | null;
  onPathChange: (path: string) => void;
  onSelectFolder: () => void;
  onDetect: () => void;
  onOpenWizard: () => void;
  onCheckup: () => void;
  onAudit: () => void;
  onGraph: () => void;
  onContract: () => void;
  onRecord: () => void;
  onHistory: () => void;
  onAssistedAnalysis: () => void;
  onCheckUpdates: () => void;
  onInstallUpdate: () => void;
  onDatabaseChange: (database: string) => void;
}

export default function ProjectPanel({
  projectPath,
  database,
  busy,
  detected,
  statuses,
  availableUpdate,
  onPathChange,
  onSelectFolder,
  onDetect,
  onOpenWizard,
  onCheckup,
  onAudit,
  onGraph,
  onContract,
  onRecord,
  onHistory,
  onAssistedAnalysis,
  onCheckUpdates,
  onInstallUpdate,
  onDatabaseChange,
}: ProjectPanelProps) {
  return (
    <aside className="coluna-lateral">
      <section className="panel" aria-label="Status das ações">
        <h2>Status</h2>
        {statuses.length === 0 ? (
          <p className="detail">Nenhuma ação executada neste projeto.</p>
        ) : (
          <>
            <div className={`status-linha status-${statuses[0].kind}`}>
              <span className="status-kind">{statusKindLabel(statuses[0].kind)}</span>
              {statusLine(statuses[0])}
            </div>
            {statuses.length > 1 && (
              <details className="detalhe-bloco">
                <summary>Mensagens anteriores ({statuses.length - 1})</summary>
                <ul className="status-list">
                  {statuses.slice(1).map((status, index) => (
                    <li key={`${status.action}-${index}`} className={`status-${status.kind}`}>
                      <span className="status-kind">{statusKindLabel(status.kind)}</span>
                      {statusLine(status)}
                    </li>
                  ))}
                </ul>
              </details>
            )}
          </>
        )}
        {busy && <p className="detail">Operação em andamento…</p>}
      </section>

      <section className="panel">
        <h2>Projeto</h2>
        <label>
          Caminho da raiz
          <input
            value={projectPath}
            onChange={(event) => onPathChange(event.target.value)}
            placeholder="C:\caminho\do\projeto"
          />
        </label>
        <p className="detail hint">
          Escolha uma pasta e faça o check-up; não é preciso conhecer contratos para começar.
          Trocar a pasta limpa os resultados anteriores.
        </p>
        {projectPath && (
          <p className="detail">
            Contrato: <code>{`${projectPath}\\auditor.toml`}</code>
          </p>
        )}
        <div className="actions">
          <button type="button" className="primario" disabled={busy} onClick={onSelectFolder}>
            Selecionar pasta
          </button>
          <button type="button" disabled={busy || !projectPath} onClick={onDetect}>
            Detectar projeto
          </button>
          {detected && (
            <button type="button" className="primario" disabled={busy} onClick={onOpenWizard}>
              {detected.contract.status === 'missing'
                ? 'Definir arquitetura'
                : 'Revisar arquitetura'}
            </button>
          )}
          <button type="button" disabled={busy || !projectPath} onClick={onCheckup}>
            Check-up rápido
          </button>
          <button
            type="button"
            className="primario"
            disabled={busy || !projectPath}
            onClick={onAudit}
          >
            Auditar / descobrir
          </button>
          <button type="button" disabled={busy || !projectPath} onClick={onGraph}>
            Ver mapa
          </button>
          <button type="button" disabled={busy || !projectPath} onClick={onContract}>
            Ver contrato
          </button>
          <button type="button" disabled={busy || !projectPath} onClick={onRecord}>
            Registrar execução
          </button>
          <button type="button" disabled={busy} onClick={onHistory}>
            Atualizar histórico
          </button>
          <button
            type="button"
            className="secundario"
            disabled={busy || !projectPath}
            onClick={onAssistedAnalysis}
          >
            Análise assistida (opcional)
          </button>
          <button type="button" disabled={busy} onClick={onCheckUpdates}>
            Verificar atualizações
          </button>
        </div>
        {availableUpdate && (
          <div className="detalhe-bloco atualizacao" id="atualizacao" aria-live="polite">
            <h3>Atualização disponível</h3>
            <p className="detail">
              Versão {availableUpdate.version}
              {availableUpdate.date ? `, publicada em ${availableUpdate.date}` : ''}.
            </p>
            {availableUpdate.notes && (
              <pre className="notas-atualizacao">{availableUpdate.notes}</pre>
            )}
            <button type="button" className="primario" disabled={busy} onClick={onInstallUpdate}>
              Instalar atualização
            </button>
            <p className="detail hint">
              Nada é baixado sem sua confirmação. No Windows o aplicativo é fechado pelo
              instalador e precisa ser aberto manualmente.
            </p>
          </div>
        )}
      </section>

      <details className="panel detalhe-bloco painel-config">
        <summary>Configurações locais</summary>
        <label>
          Banco de histórico
          <input
            value={database}
            onChange={(event) => onDatabaseChange(event.target.value)}
            placeholder="data/auditor.db"
          />
        </label>
        <p className="detail">
          Por padrão, o histórico fica no diretório de dados do aplicativo e sobrevive a
          atualizações. O contrato é somente leitura.
        </p>
      </details>
    </aside>
  );
}
