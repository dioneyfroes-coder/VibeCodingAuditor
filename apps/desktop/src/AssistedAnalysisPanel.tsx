/// Painel separado da análise assistida opcional.
///
/// Toda decisão de conteúdo e validação vem de `auditor-ai` via Tauri. Aqui a
/// pessoa revisa a prévia exata, autoriza ou não o envio local e consulta o
/// resultado com fontes; nenhuma regra de auditoria é implementada na interface.

import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';

import { copyText } from './aiContextView.js';
import {
  AI_TASK_LABELS,
  AI_TASK_QUESTIONS,
  ASSISTED_PRIVACY_NOTICE,
  analysisSections,
  assistedAnalysisText,
  claimOrigin,
  claimOriginLabel,
  confidenceLabel,
  executionDate,
  previewEvidenceLines,
  previewSummaryLines,
  sourceLabel,
  type AiProviderConfig,
  type AiPreview,
  type AiTask,
  type AssistedAnalysis,
} from './assistedAnalysis.js';
import { assistedStatus, errorStatus, type ActionStatus } from './status.js';

const CONTEXTUAL_TASKS: Array<Exclude<AiTask, 'builder_profile_suggestion'>> = [
  'document_summary',
  'pattern_recognition',
  'intent_implementation_comparison',
];

interface AssistedAnalysisPanelProps {
  root: string;
  onStatus: (status: ActionStatus) => void;
  onManualContext: () => void;
}

export default function AssistedAnalysisPanel({
  root,
  onStatus,
  onManualContext,
}: AssistedAnalysisPanelProps) {
  const [config, setConfig] = useState<AiProviderConfig>({
    endpoint: 'http://127.0.0.1:11434/v1/chat/completions',
    model: '',
    timeout_ms: 15000,
    max_context_bytes: 262144,
  });
  const [task, setTask] = useState<Exclude<AiTask, 'builder_profile_suggestion'>>(
    'intent_implementation_comparison',
  );
  const [question, setQuestion] = useState(
    AI_TASK_QUESTIONS.intent_implementation_comparison,
  );
  const [preview, setPreview] = useState<AiPreview | null>(null);
  const [result, setResult] = useState<AssistedAnalysis | null>(null);
  const [confirmed, setConfirmed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState(false);
  const [sourceMessage, setSourceMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    invoke<AiProviderConfig>('ai_provider_defaults')
      .then((defaults) => {
        if (active) {
          setConfig(defaults);
        }
      })
      .catch(() => {
        // Mantém os padrões locais exibidos quando a leitura falha.
      });
    return () => {
      active = false;
    };
  }, []);

  /// Qualquer edição invalida a prévia e a confirmação anterior.
  const invalidatePreview = () => {
    setPreview(null);
    setConfirmed(false);
    setCopied(false);
  };

  const updateConfig = (field: keyof AiProviderConfig, value: string | number) => {
    setConfig((current) => ({ ...current, [field]: value }));
    invalidatePreview();
  };

  const chooseTask = (next: Exclude<AiTask, 'builder_profile_suggestion'>) => {
    setTask(next);
    setQuestion(AI_TASK_QUESTIONS[next]);
    invalidatePreview();
  };

  const preparePreview = async () => {
    setBusy(true);
    setResult(null);
    setSourceMessage(null);
    try {
      const next = await invoke<AiPreview>('ai_preview', {
        path: root,
        question,
        task,
        config,
      });
      setPreview(next);
      setConfirmed(false);
      onStatus(assistedStatus('prévia pronta para revisão; nada foi enviado', 'info'));
    } catch (failure) {
      setPreview(null);
      onStatus(errorStatus('assisted', failure));
    } finally {
      setBusy(false);
    }
  };

  const sendAuthorized = async () => {
    if (!preview || !confirmed) {
      return;
    }
    setBusy(true);
    try {
      const analysis = await invoke<AssistedAnalysis>('ai_analyze', {
        path: root,
        question: preview.request.question,
        task: preview.request.task,
        config,
        expectedFingerprint: preview.fingerprint,
        confirmed: true,
      });
      setResult(analysis);
      setCopied(false);
      onStatus(assistedStatus('análise assistida recebida e validada localmente', 'success'));
    } catch (failure) {
      onStatus(errorStatus('assisted', failure));
    } finally {
      setBusy(false);
    }
  };

  const copyResult = async () => {
    if (!result) {
      return;
    }
    try {
      await copyText(assistedAnalysisText(result));
      setCopied(true);
      onStatus(assistedStatus('análise com fontes copiada', 'success'));
    } catch (failure) {
      onStatus(errorStatus('assisted', failure));
    }
  };

  const revealSource = async (path: string | undefined, lines: string | undefined) => {
    if (!path) {
      setSourceMessage('Fato determinístico: não há arquivo para revelar.');
      return;
    }
    try {
      const opened = await invoke<string>('reveal_ai_source', { root, path, lines: lines ?? null });
      setSourceMessage(`Arquivo revelado: ${opened}`);
    } catch (failure) {
      setSourceMessage(String(failure));
      onStatus(errorStatus('assisted', failure));
    }
  };

  const analysis = result?.analysis ?? null;

  return (
    <section className="detalhe-bloco assistida" aria-label="Análise assistida">
      <h3>Análise assistida</h3>
      <p className="detail">{ASSISTED_PRIVACY_NOTICE}</p>

      <div className="assistida-config">
        <label htmlFor="assistida-endpoint">Endpoint local (loopback)</label>
        <input
          id="assistida-endpoint"
          type="text"
          value={config.endpoint}
          onChange={(event) => updateConfig('endpoint', event.target.value)}
        />
        <label htmlFor="assistida-modelo">Modelo do serviço local</label>
        <input
          id="assistida-modelo"
          type="text"
          value={config.model}
          onChange={(event) => updateConfig('model', event.target.value)}
        />
        <label htmlFor="assistida-timeout">Tempo limite (ms)</label>
        <input
          id="assistida-timeout"
          type="number"
          min={1000}
          max={300000}
          value={config.timeout_ms}
          onChange={(event) => updateConfig('timeout_ms', Number(event.target.value))}
        />
        <label htmlFor="assistida-limite">Limite de contexto (bytes)</label>
        <input
          id="assistida-limite"
          type="number"
          min={1024}
          max={1048576}
          value={config.max_context_bytes}
          onChange={(event) => updateConfig('max_context_bytes', Number(event.target.value))}
        />
        <label htmlFor="assistida-tarefa">Pergunta assistida</label>
        <select
          id="assistida-tarefa"
          value={task}
          onChange={(event) =>
            chooseTask(event.target.value as Exclude<AiTask, 'builder_profile_suggestion'>)
          }
        >
          {CONTEXTUAL_TASKS.map((name) => (
            <option key={name} value={name}>
              {AI_TASK_LABELS[name]}
            </option>
          ))}
        </select>
        <label htmlFor="assistida-pergunta">Pergunta</label>
        <textarea
          id="assistida-pergunta"
          rows={2}
          value={question}
          onChange={(event) => {
            setQuestion(event.target.value);
            invalidatePreview();
          }}
        />
      </div>

      <div className="actions">
        <button type="button" onClick={preparePreview} disabled={busy}>
          Preparar prévia do envio
        </button>
        <button type="button" className="secundario" onClick={onManualContext} disabled={busy}>
          Preparar contexto manual para copiar
        </button>
      </div>

      {preview && (
        <section className="detalhe-bloco assistida-previa" aria-label="Prévia do pedido">
          <h4>Revise o que seria enviado</h4>
          <ul>
            {previewSummaryLines(preview).map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
          <details>
            <summary>Instruções fixas do pedido ({preview.request.system_prompt.length} caracteres)</summary>
            <p className="detail">{preview.request.system_prompt}</p>
          </details>
          <details open>
            <summary>Documentos e fatos incluídos ({preview.request.evidence.length})</summary>
            <ul className="lista-evidencias">
              {previewEvidenceLines(preview.request).map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
          </details>
          <label className="confirmacao">
            <input
              type="checkbox"
              checked={confirmed}
              onChange={(event) => setConfirmed(event.target.checked)}
            />
            Revisei a lista acima e autorizo o envio somente para o serviço local informado.
          </label>
          <div className="actions">
            <button type="button" onClick={sendAuthorized} disabled={!confirmed || busy}>
              Analisar com IA (serviço local)
            </button>
          </div>
        </section>
      )}

      {analysis && result && (
        <section className="detalhe-bloco assistida-resultado" aria-label="Resultado da análise assistida">
          <h4>Leitura assistida — revisão humana obrigatória</h4>
          <p className="detail">
            Provedor: {result.provider} · Modelo: {result.model} · Executado em:{' '}
            {executionDate(result.executed_at_epoch_seconds)} · Confiança qualitativa:{' '}
            {confidenceLabel(analysis.confidence)}. A análise não gera achados, não aprova
            dependências e não altera o contrato.
          </p>

          {analysisSections(analysis).map((section) => (
            <div key={section.title} className="assistida-secao">
              <h5>{section.title}</h5>
              {section.claims.length === 0 ? (
                <p className="detail">Não foi possível determinar com as evidências enviadas.</p>
              ) : (
                <ul>
                  {section.claims.map((claim, index) => (
                    <li key={`${section.title}-${index}`}>
                      <strong>({claimOriginLabel(claimOrigin(claim, analysis.sources))})</strong>{' '}
                      {claim.text}
                      {claim.evidence_ids.length > 0 && (
                        <span className="detail"> — fontes: {claim.evidence_ids.join(', ')}</span>
                      )}
                    </li>
                  ))}
                </ul>
              )}
            </div>
          ))}

          <div className="assistida-secao">
            <h5>Próximos passos</h5>
            <ul>
              {analysis.next_steps.map((step) => (
                <li key={step}>{step}</li>
              ))}
            </ul>
          </div>

          <div className="assistida-secao">
            <h5>Perguntas em aberto</h5>
            <ul>
              {analysis.open_questions.map((question) => (
                <li key={question}>{question}</li>
              ))}
            </ul>
          </div>

          <details>
            <summary>Fontes citadas ({analysis.sources.length})</summary>
            <ul>
              {analysis.sources.map((source) => (
                <li key={source.evidence_id}>
                  <code>{source.evidence_id}</code> — {sourceLabel(source)}: “{source.quote}”
                  {source.path && (
                    <button
                      type="button"
                      className="linklike"
                      onClick={() => revealSource(source.path, source.lines)}
                    >
                      Abrir arquivo citado
                    </button>
                  )}
                </li>
              ))}
            </ul>
            {sourceMessage && (
              <p className="detail" role="status" aria-live="polite">
                {sourceMessage}
              </p>
            )}
          </details>

          <details>
            <summary>Limitações ({analysis.limitations.length})</summary>
            <ul>
              {analysis.limitations.map((limitation) => (
                <li key={limitation}>{limitation}</li>
              ))}
            </ul>
          </details>

          <div className="actions">
            <button type="button" onClick={copyResult}>
              Copiar análise com fontes
            </button>
          </div>
          <p className="detail" role="status" aria-live="polite">
            {copied ? 'Análise com fontes copiada para a área de transferência.' : ''}
          </p>
        </section>
      )}
    </section>
  );
}
