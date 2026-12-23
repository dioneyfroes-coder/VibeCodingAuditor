/// Sugestão assistida opcional de perfil dentro do Architecture Builder.
///
/// A sugestão nunca é aplicada nem gravada automaticamente: a pessoa revisa a
/// prévia, autoriza o envio local e só depois confirma a aplicação ao rascunho.
/// A gravação de `auditor.toml` continua exclusiva do fluxo de diff e confirmação
/// já existente no Builder.

import { invoke } from '@tauri-apps/api/core';
import { useState } from 'react';

import {
  ASSISTED_PRIVACY_NOTICE,
  AI_TASK_LABELS,
  builderProfileLabel,
  builderSuggestionText,
  claimKind,
  claimKindLabel,
  previewEvidenceLines,
  previewSummaryLines,
  type AiPreview,
  type AiProviderConfig,
  type AssistedBuilderSuggestion,
} from './assistedAnalysis.js';
import { copyText } from './aiContextView.js';
import type { BuilderProfile } from './builderFlow.js';
import { assistedStatus, errorStatus, type ActionStatus } from './status.js';

interface BuilderSuggestionPanelProps {
  root: string;
  config: AiProviderConfig;
  onStatus: (status: ActionStatus) => void;
  onApply: (profile: BuilderProfile) => void;
}

/// Pergunta fixa usada também pelo comando Tauri; evita divergência de prévia.
const BUILDER_QUESTION =
  'Qual dos perfis existentes (modular_monolith, layered_monolith, clean_hexagonal) é mais compatível com as evidências observadas? Justifique com citações ou diga que não foi possível determinar.';

export default function BuilderSuggestionPanel({
  root,
  config,
  onStatus,
  onApply,
}: BuilderSuggestionPanelProps) {
  const [preview, setPreview] = useState<AiPreview | null>(null);
  const [result, setResult] = useState<AssistedBuilderSuggestion | null>(null);
  const [confirmed, setConfirmed] = useState(false);
  const [appliedProfile, setAppliedProfile] = useState<BuilderProfile | null>(null);
  const [copied, setCopied] = useState(false);
  const [busy, setBusy] = useState(false);

  const invalidate = () => {
    setPreview(null);
    setResult(null);
    setConfirmed(false);
    setAppliedProfile(null);
    setCopied(false);
  };

  const preparePreview = async () => {
    setBusy(true);
    invalidate();
    try {
      const next = await invoke<AiPreview>('ai_preview', {
        path: root,
        question: BUILDER_QUESTION,
        task: 'builder_profile_suggestion',
        config,
      });
      setPreview(next);
      onStatus(assistedStatus('prévia da sugestão pronta; nada foi enviado', 'info'));
    } catch (failure) {
      onStatus(errorStatus('assisted', failure));
    } finally {
      setBusy(false);
    }
  };

  const requestSuggestion = async () => {
    if (!preview || !confirmed) {
      return;
    }
    setBusy(true);
    try {
      const assisted = await invoke<AssistedBuilderSuggestion>('ai_builder_suggestion', {
        path: root,
        question: BUILDER_QUESTION,
        config,
        expectedFingerprint: preview.fingerprint,
        confirmed: true,
      });
      setResult(assisted);
      onStatus(assistedStatus('sugestão recebida e validada; nenhum perfil foi aplicado', 'success'));
    } catch (failure) {
      onStatus(errorStatus('assisted', failure));
    } finally {
      setBusy(false);
    }
  };

  const copySuggestion = async () => {
    if (!result) {
      return;
    }
    try {
      await copyText(builderSuggestionText(result));
      setCopied(true);
      onStatus(assistedStatus('sugestão copiada', 'success'));
    } catch (failure) {
      onStatus(errorStatus('assisted', failure));
    }
  };

  return (
    <section className="detalhe-bloco builder-sugestao" aria-label="Sugestão assistida de perfil">
      <h4>Sugestão assistida de perfil (opcional)</h4>
      <p className="detail">{ASSISTED_PRIVACY_NOTICE}</p>
      <p className="detail">
        A sugestão será limitada aos perfis já existentes no Builder e só altera o rascunho se você
        confirmar depois de ler o resultado. O contrato só é gravado no fluxo normal de revisão e
        confirmação.
      </p>
      <div className="actions">
        <button type="button" onClick={preparePreview} disabled={busy}>
          Preparar prévia da sugestão
        </button>
      </div>

      {preview && (
        <section className="detalhe-bloco" aria-label="Prévia da sugestão">
          <h5>Revise o que seria enviado</h5>
          <ul>
            {previewSummaryLines(preview).map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
          <details>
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
            <button type="button" onClick={requestSuggestion} disabled={!confirmed || busy}>
              Analisar com IA e pedir sugestão (serviço local)
            </button>
          </div>
        </section>
      )}

      {result && (
        <section className="detalhe-bloco" aria-label="Resultado da sugestão">
          <h5>Perfil sugerido: {builderProfileLabel(result.suggestion.profile)}</h5>
          <p className="detail">
            {AI_TASK_LABELS.builder_profile_suggestion} · Provedor: {result.provider} · Modelo:{' '}
            {result.model}. Revisão humana obrigatória.
          </p>
          <ul>
            {result.suggestion.rationale.map((claim, index) => (
              <li key={index}>
                <strong>({claimKindLabel(claimKind(claim))})</strong> {claim.text}
                {claim.evidence_ids.length > 0 && (
                  <span className="detail"> — fontes: {claim.evidence_ids.join(', ')}</span>
                )}
              </li>
            ))}
          </ul>
          <details>
            <summary>Limitações ({result.suggestion.limitations.length})</summary>
            <ul>
              {result.suggestion.limitations.map((limitation) => (
                <li key={limitation}>{limitation}</li>
              ))}
            </ul>
          </details>
          <div className="actions">
            <button type="button" onClick={copySuggestion}>
              Copiar sugestão
            </button>
            {result.suggestion.profile !== null && (
              <button
                type="button"
                onClick={() => {
                  const profile = result.suggestion.profile;
                  if (profile !== null) {
                    setAppliedProfile(profile);
                    onApply(profile);
                  }
                }}
              >
                Aplicar {builderProfileLabel(result.suggestion.profile)} ao rascunho
              </button>
            )}
          </div>
          {appliedProfile && (
            <p className="detail" role="status" aria-live="polite">
              Perfil {builderProfileLabel(appliedProfile)} aplicado ao rascunho local. Nada foi
              gravado em <code>auditor.toml</code>.
            </p>
          )}
          {copied && (
            <p className="detail" role="status" aria-live="polite">
              Sugestão copiada para a área de transferência.
            </p>
          )}
        </section>
      )}
    </section>
  );
}
