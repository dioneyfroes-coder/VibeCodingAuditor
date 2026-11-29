import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState, type ReactNode } from 'react';

import BuilderChoices from './BuilderChoices.js';
import {
  BUILDER_STEPS,
  addDraftDomain,
  addDraftException,
  addDraftLayer,
  addDraftModule,
  addDraftRule,
  choiceForProfile,
  complianceLines,
  decideObservedDependency,
  detectedStatus,
  diffLinePrefix,
  diffSummary,
  effectsLine,
  evidenceLine,
  exceptionLines,
  nextStep,
  observationLines,
  observedDecisionItems,
  previousStep,
  profileForChoice,
  removeDraftDomain,
  removeDraftException,
  removeDraftModule,
  removeDraftRule,
  renameDraftLayer,
  renameDraftModule,
  saveAuthorization,
  saveConfirmationText,
  savedOutcomeLine,
  setProfile,
  setResolution,
  toggleLayerModule,
  updateDraftDomain,
  updateDraftException,
  updateDraftLayer,
  updateDraftModule,
  updateDraftRule,
  validationMessage,
  warningText,
  type BuilderChoiceId,
  type ContractDiff,
  type ContractDraft,
  type DiscoveryReport,
  type DraftEffects,
  type DraftLayer,
  type ProjectRunStatus,
  type SaveOutcome,
  type ValidationResult,
} from './builderFlow.js';
import { builderStatus, type ActionStatus } from './status.js';

interface BuilderWizardProps {
  root: string;
  onStatus: (status: ActionStatus) => void;
  onClose: () => void;
  /// Atualiza o estado externo depois de uma gravação aprovada.
  onSaved?: () => Promise<void> | void;
}

/// Linhas de texto viram padrões; linhas vazias não são enviadas ao núcleo.
function patternLines(value: string): string[] {
  return value
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
}

function patternText(patterns: string[]): string {
  return patterns.join('\n');
}

/// Assistente somente leitura até a confirmação final da Etapa 4.6.
export default function BuilderWizard({ root, onStatus, onClose, onSaved }: BuilderWizardProps) {
  const [draft, setDraft] = useState<ContractDraft | null>(null);
  const [report, setReport] = useState<DiscoveryReport | null>(null);
  const [step, setStep] = useState(0);
  const [choiceId, setChoiceId] = useState<BuilderChoiceId>('basico');
  const [validation, setValidation] = useState<ValidationResult | null>(null);
  const [preview, setPreview] = useState<string | null>(null);
  const [effects, setEffects] = useState<DraftEffects | null>(null);
  const [diff, setDiff] = useState<ContractDiff | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [saveOutcome, setSaveOutcome] = useState<SaveOutcome | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setBusy(true);
    (async () => {
      try {
        const mode = await invoke<ProjectRunStatus>('load_project', { path: root });
        const [initialDraft, discovery] = await Promise.all([
          invoke<ContractDraft>('start_draft', { path: root }),
          mode.mode === 'discovery'
            ? invoke<DiscoveryReport>('discover_project', { path: root })
            : Promise.resolve(null),
        ]);
        if (!active) {
          return;
        }
        setDraft(initialDraft);
        setChoiceId(choiceForProfile(initialDraft.profile));
        setReport(discovery);
        onStatus(builderStatus(detectedStatus(mode), 'success'));
      } catch (failure) {
        if (active) {
          setError(String(failure));
          onStatus(builderStatus(String(failure), 'error'));
        }
      } finally {
        if (active) {
          setBusy(false);
        }
      }
    })();
    return () => {
      active = false;
    };
  }, [root, onStatus]);

  /// Toda edição invalida a prévia e qualquer confirmação anterior.
  const mutate = (change: (current: ContractDraft) => ContractDraft) => {
    setDraft((current) => (current ? change(current) : current));
    setValidation(null);
    setPreview(null);
    setEffects(null);
    setDiff(null);
    setConfirming(false);
    setSaveOutcome(null);
    setSaveError(null);
  };

  /// O preset de camadas vem do núcleo; a interface não repete direções permitidas.
  const chooseProfile = async (profile: ContractDraft['profile']) => {
    try {
      const preset = await invoke<DraftLayer[]>('preset_layers', { profile });
      mutate((current) => setProfile(current, profile, preset));
    } catch (failure) {
      onStatus(builderStatus(String(failure), 'error'));
    }
  };

  /// Primeira pergunta: escolhe um perfil já suportado pelo núcleo, sem gravar nada.
  const chooseSimple = (id: BuilderChoiceId) => {
    setChoiceId(id);
    void chooseProfile(profileForChoice(id));
  };

  const review = async () => {
    if (!draft) {
      return;
    }
    setBusy(true);
    try {
      const result = await invoke<ValidationResult>('validate_contract_draft', { draft });
      setValidation(result);
      const nextPreview = result.valid
        ? await invoke<string>('preview_contract', { draft })
        : null;
      setPreview(nextPreview);
      setEffects(await invoke<DraftEffects>('draft_effects', { draft }));
      setDiff(
        nextPreview === null
          ? null
          : await invoke<ContractDiff>('contract_diff', { path: root, draft }),
      );
      setSaveOutcome(null);
      setSaveError(null);
      setConfirming(false);
      onStatus(
        builderStatus(validationMessage(result), result.valid ? 'success' : 'error'),
      );
    } catch (failure) {
      setDiff(null);
      onStatus(builderStatus(String(failure), 'error'));
    } finally {
      setBusy(false);
    }
  };

  /// Gravação acontece somente depois da segunda confirmação explícita.
  const confirmSave = async () => {
    if (!draft || !diff || !validation?.valid) {
      return;
    }
    setBusy(true);
    try {
      const outcome = await invoke<SaveOutcome>('save_contract', {
        path: root,
        draft,
        authorization: saveAuthorization(diff),
      });
      await invoke<void>('register_project', { path: root });
      const observations = await invoke<DiscoveryReport>('discover_project', { path: root });
      setSaveOutcome(outcome);
      setReport(observations);
      setConfirming(false);
      setSaveError(null);
      onStatus(
        builderStatus(
          `${savedOutcomeLine(outcome)} · ${outcome.replaced ? 'contrato substituído' : 'contrato criado'}`,
          'success',
        ),
      );
      try {
        await onSaved?.();
      } catch (refreshFailure) {
        onStatus(
          builderStatus(
            `Contrato gravado; falha ao atualizar a interface: ${String(refreshFailure)}`,
            'error',
          ),
        );
      }
    } catch (failure) {
      setSaveError(String(failure));
      onStatus(builderStatus(String(failure), 'error'));
    } finally {
      setBusy(false);
    }
  };

  if (busy && draft === null) {
    return (
      <section className="panel" id="painel-builder">
        <h2>Architecture Builder</h2>
        <p className="detail">Raiz: {root}</p>
        <p className="detail">Carregando descoberta e rascunho…</p>
      </section>
    );
  }

  if (error !== null && draft === null) {
    return (
      <section className="panel" id="painel-builder">
        <h2>Architecture Builder</h2>
        <p className="status-error">{error}</p>
        <button type="button" onClick={onClose}>
          Fechar
        </button>
      </section>
    );
  }

  if (draft === null) {
    return null;
  }

  const current = BUILDER_STEPS[step];
  const keyFor = (source: string, target: string) => `${source}->${target}`;

  const discoveryStep = () => (
    <>
      <h3>Primeiro, sobre seu projeto</h3>
      <label>
        Nome do projeto
        <input
          value={draft.project_name}
          onChange={(event) => mutate((currentDraft) => ({
            ...currentDraft,
            project_name: event.target.value,
          }))}
        />
      </label>
      <p className="detail">
        Não é preciso conhecer camadas ou domínios. Escolha uma intenção; você pode mudar depois.
      </p>
      <BuilderChoices selected={choiceId} onSelect={chooseSimple} />
      <p className="hint">
        A escolha apenas orienta a proposta inicial. Nenhum arquivo é criado ou alterado nesta etapa.
      </p>
      <p className="hint">{warningText()}</p>
      <h3>O que o programa observou</h3>
      <h4>Módulos candidatos</h4>
      {report?.candidates.candidate_modules.length ? (
        <ul className="builder-list">
          {report.candidates.candidate_modules.map((candidate) => (
            <li key={`${candidate.name}-${candidate.path}`}>
              <strong>{candidate.name}</strong> [{candidate.category}] <code>{candidate.path}</code>
              <ul className="detail">
                {candidate.evidence.map((evidence) => (
                  <li key={evidence}>{evidenceLine(evidence)}</li>
                ))}
              </ul>
            </li>
          ))}
        </ul>
      ) : (
        <p className="detail">Nenhum módulo candidato; é possível configurar manualmente.</p>
      )}
      <h4>Relações observadas</h4>
      {report?.candidates.observed_dependencies.length ? (
        <ul className="builder-list">
          {report.candidates.observed_dependencies.map((dependency) => (
            <li key={keyFor(dependency.source, dependency.target)}>
              <code>{dependency.source}</code> → <code>{dependency.target}</code> [{dependency.resolution}]
              <div className="detail">{dependency.detail}</div>
              {dependency.evidence && (
                <div className="detail">evidência: {evidenceLine(dependency.evidence)}</div>
              )}
            </li>
          ))}
        </ul>
      ) : (
        <p className="detail">Nenhuma relação observada nos analisadores disponíveis.</p>
      )}
      <h4>Cobertura</h4>
      {report?.candidates.languages.length ? (
        <ul className="detail">
          {report.candidates.languages.map((language) => (
            <li key={language.extension}>
              {language.extension}: {language.files} arquivo(s) ·{' '}
              {language.analyzer ?? 'sem analisador'}
            </li>
          ))}
        </ul>
      ) : (
        <p className="detail">Nenhum arquivo com analisador conhecido.</p>
      )}
      <h4>Ambiguidades e limitações</h4>
      <ul className="detail">
        {(report?.candidates.ambiguities ?? []).map((ambiguity) => (
          <li key={`${ambiguity.subject}-${ambiguity.detail}`}>
            {ambiguity.subject}: {ambiguity.detail}
          </li>
        ))}
        {(report?.candidates.limitations ?? []).map((limitation) => (
          <li key={limitation}>{limitation}</li>
        ))}
      </ul>
      {draft.pending_decisions.length > 0 && (
        <p className="detail">
          {draft.pending_decisions.length} decisão(ões) pendente(s) registrada(s) no rascunho.
        </p>
      )}
    </>
  );

  const scopeStep = () => (
    <>
      <label>
        Nome do projeto
        <input
          value={draft.project_name}
          onChange={(event) => mutate((currentDraft) => ({
            ...currentDraft,
            project_name: event.target.value,
          }))}
        />
      </label>
      <label>
        Inclusões (um padrão por linha)
        <textarea
          rows={4}
          value={patternText(draft.include)}
          onChange={(event) => mutate((currentDraft) => ({
            ...currentDraft,
            include: patternLines(event.target.value),
          }))}
        />
      </label>
      <label>
        Exclusões (um padrão por linha)
        <textarea
          rows={4}
          value={patternText(draft.exclude)}
          onChange={(event) => mutate((currentDraft) => ({
            ...currentDraft,
            exclude: patternLines(event.target.value),
          }))}
        />
      </label>
      <p className="detail">O contrato gerado será v3, mesmo ao revisar um contrato v1 ou v2.</p>
    </>
  );

  const organizationStep = () => (
    <>
      <p className="detail">
        Estas são as mesmas opções da primeira etapa, com os nomes técnicos ao lado. O perfil
        escolhido não é escrito no contrato; somente as camadas resultantes.
      </p>
      <BuilderChoices selected={choiceId} onSelect={chooseSimple} />
      <p className="detail">
        Estilo: <code>{draft.style}</code>. Perfis em camadas gravam <code>architecture.layers</code>.
      </p>
    </>
  );

  const modulesStep = () => (
    <>
      {draft.modules.length === 0 ? (
        <p className="detail">Nenhum módulo. Adicione um módulo manual ou volte à descoberta.</p>
      ) : (
        <ul className="builder-list">
          {draft.modules.map((module) => (
            <li key={module.name} className="builder-card">
              <div className="builder-grid">
                <label>
                  Nome
                  <input
                    value={module.name}
                    onChange={(event) => mutate((currentDraft) =>
                      renameDraftModule(currentDraft, module.name, event.target.value),
                    )}
                  />
                </label>
                <label>
                  Path
                  <input
                    value={module.path}
                    onChange={(event) => mutate((currentDraft) =>
                      updateDraftModule(currentDraft, module.name, { path: event.target.value }),
                    )}
                  />
                </label>
              </div>
              <label>
                Responsabilidade (texto livre)
                <input
                  value={module.responsibility}
                  onChange={(event) => mutate((currentDraft) =>
                    updateDraftModule(currentDraft, module.name, {
                      responsibility: event.target.value,
                    }),
                  )}
                />
              </label>
              <label className="choice">
                <input
                  type="checkbox"
                  checked={!module.needs_confirmation}
                  onChange={(event) => mutate((currentDraft) =>
                    updateDraftModule(currentDraft, module.name, {
                      needs_confirmation: !event.target.checked,
                    }),
                  )}
                />
                Confirmar módulo
              </label>
              {module.evidence.length > 0 && (
                <ul className="detail">
                  {module.evidence.map((evidence) => (
                    <li key={evidence}>evidência: {evidenceLine(evidence)}</li>
                  ))}
                </ul>
              )}
              <button type="button" onClick={() => mutate((currentDraft) => removeDraftModule(currentDraft, module.name))}>
                Remover
              </button>
            </li>
          ))}
        </ul>
      )}
      <button type="button" onClick={() => mutate(addDraftModule)}>
        Adicionar módulo
      </button>
    </>
  );

  const layersStep = () => {
    if (draft.profile === 'modular_monolith') {
      return (
        <p className="detail">
          O perfil sem camadas não grava <code>architecture.layers</code>. Volte à etapa
          Organização para usar camadas.
        </p>
      );
    }
    return (
      <>
        {draft.layers.length === 0 && <p className="detail">Nenhuma camada declarada.</p>}
        <ul className="builder-list">
          {draft.layers.map((layer) => (
            <li key={layer.name} className="builder-card">
              <label>
                Nome da camada
                <input
                  value={layer.name}
                  onChange={(event) => mutate((currentDraft) =>
                    renameDraftLayer(currentDraft, layer.name, event.target.value),
                  )}
                />
              </label>
              <fieldset>
                <legend>Módulos da camada</legend>
                {draft.modules.map((module) => (
                  <label key={module.name} className="choice">
                    <input
                      type="checkbox"
                      checked={layer.modules.includes(module.name)}
                      onChange={() => mutate((currentDraft) =>
                        toggleLayerModule(currentDraft, layer.name, module.name),
                      )}
                    />
                    {module.name}
                  </label>
                ))}
              </fieldset>
              <label>
                Camadas permitidas como destino (uma por linha)
                <textarea
                  rows={2}
                  value={patternText(layer.allowed_dependencies)}
                  onChange={(event) => mutate((currentDraft) =>
                    updateDraftLayer(currentDraft, layer.name, {
                      allowed_dependencies: patternLines(event.target.value),
                    }),
                  )}
                />
              </label>
            </li>
          ))}
        </ul>
        <button type="button" onClick={() => mutate(addDraftLayer)}>
          Adicionar camada
        </button>
      </>
    );
  };

  const domainsStep = () => (
    <>
      <p className="detail">
        Domínios são recortes opcionais: um módulo pertence a no máximo um domínio.
      </p>
      {draft.domains.length === 0 && <p className="detail">Nenhum domínio declarado.</p>}
      <ul className="builder-list">
        {draft.domains.map((domain) => (
          <li key={domain.name} className="builder-card">
            <label>
              Nome
              <input
                value={domain.name}
                onChange={(event) => mutate((current) =>
                  updateDraftDomain(current, domain.name, { name: event.target.value }),
                )}
              />
            </label>
            <label>
              Módulos (separados por vírgula)
              <input
                value={domain.modules.join(', ')}
                onChange={(event) => mutate((current) =>
                  updateDraftDomain(current, domain.name, {
                    modules: patternLines(event.target.value.replace(/,/g, '\n')),
                  }),
                )}
              />
            </label>
            <label>
              Domínios permitidos como destino
              <input
                value={domain.allowed_dependencies.join(', ')}
                onChange={(event) => mutate((current) =>
                  updateDraftDomain(current, domain.name, {
                    allowed_dependencies: patternLines(event.target.value.replace(/,/g, '\n')),
                  }),
                )}
              />
            </label>
            <button type="button" onClick={() => mutate((current) => removeDraftDomain(current, domain.name))}>
              Remover
            </button>
          </li>
        ))}
      </ul>
      <button type="button" onClick={() => mutate(addDraftDomain)}>
        Adicionar domínio
      </button>
    </>
  );

  const rulesStep = () => (
    <>
      <p className="detail">
        Regras são declarativas: apenas escopo, origem, destino e severidade. Nenhum texto livre
        é executado.
      </p>
      {draft.rules.length === 0 && <p className="detail">Nenhuma regra personalizada.</p>}
      <ul className="builder-list">
        {draft.rules.map((rule) => (
          <li key={rule.id} className="builder-card">
            <div className="builder-grid">
              <label>
                ID
                <input
                  value={rule.id}
                  onChange={(event) => mutate((current) =>
                    updateDraftRule(current, rule.id, { id: event.target.value }),
                  )}
                />
              </label>
              <label>
                Escopo
                <select
                  value={rule.scope}
                  onChange={(event) => mutate((current) =>
                    updateDraftRule(current, rule.id, {
                      scope: event.target.value as typeof rule.scope,
                    }),
                  )}
                >
                  <option value="module">módulo</option>
                  <option value="layer">camada</option>
                  <option value="domain">domínio</option>
                </select>
              </label>
              <label>
                Origem
                <input
                  value={rule.from}
                  onChange={(event) => mutate((current) =>
                    updateDraftRule(current, rule.id, { from: event.target.value }),
                  )}
                />
              </label>
              <label>
                Destino
                <input
                  value={rule.to}
                  onChange={(event) => mutate((current) =>
                    updateDraftRule(current, rule.id, { to: event.target.value }),
                  )}
                />
              </label>
              <label>
                Severidade
                <select
                  value={rule.severity}
                  onChange={(event) => mutate((current) =>
                    updateDraftRule(current, rule.id, {
                      severity: event.target.value as typeof rule.severity,
                    }),
                  )}
                >
                  <option value="error">erro</option>
                  <option value="needs_review">precisa de revisão</option>
                </select>
              </label>
            </div>
            <label>
              Justificativa
              <input
                value={rule.justification}
                onChange={(event) => mutate((current) =>
                  updateDraftRule(current, rule.id, { justification: event.target.value }),
                )}
              />
            </label>
            <button type="button" onClick={() => mutate((current) => removeDraftRule(current, rule.id))}>
              Remover
            </button>
          </li>
        ))}
      </ul>
      <button type="button" onClick={() => mutate(addDraftRule)}>
        Adicionar regra
      </button>
    </>
  );

  const exceptionsStep = () => (
    <>
      <p className="detail">
        Cada exceção precisa de justificativa. Ela suprime o achado, mas permanece visível no
        relatório e no histórico; <code>expires_on</code> é só data de revisão humana.
      </p>
      {draft.exceptions.length === 0 && <p className="detail">Nenhuma exceção declarada.</p>}
      <ul className="builder-list">
        {draft.exceptions.map((exception, index) => (
          <li key={`${exception.rule}-${exception.from}-${exception.to}-${index}`} className="builder-card">
            <div className="builder-grid">
              <label>
                Regra
                <input
                  value={exception.rule}
                  onChange={(event) => mutate((current) =>
                    updateDraftException(current, index, { rule: event.target.value }),
                  )}
                />
              </label>
              <label>
                Origem
                <input
                  value={exception.from}
                  onChange={(event) => mutate((current) =>
                    updateDraftException(current, index, { from: event.target.value }),
                  )}
                />
              </label>
              <label>
                Destino
                <input
                  value={exception.to}
                  onChange={(event) => mutate((current) =>
                    updateDraftException(current, index, { to: event.target.value }),
                  )}
                />
              </label>
              <label>
                Arquivo exato (opcional)
                <input
                  value={exception.path ?? ''}
                  onChange={(event) => mutate((current) =>
                    updateDraftException(current, index, { path: event.target.value || undefined }),
                  )}
                />
              </label>
              <label>
                Revisão em (opcional)
                <input
                  value={exception.expires_on ?? ''}
                  onChange={(event) => mutate((current) =>
                    updateDraftException(current, index, {
                      expires_on: event.target.value || undefined,
                    }),
                  )}
                />
              </label>
            </div>
            <label>
              Justificativa
              <input
                value={exception.justification}
                onChange={(event) => mutate((current) =>
                  updateDraftException(current, index, { justification: event.target.value }),
                )}
              />
            </label>
            <button type="button" onClick={() => mutate((current) => removeDraftException(current, index))}>
              Remover
            </button>
          </li>
        ))}
      </ul>
      <button type="button" onClick={() => mutate(addDraftException)}>
        Adicionar exceção
      </button>
    </>
  );

  const dependenciesStep = () => (
    <>
      <p className="hint">{warningText()}</p>
      {draft.observed_dependencies.length === 0 && (
        <p className="detail">Nenhuma relação observada; dependências podem ser digitadas nos módulos.</p>
      )}
      <ul className="builder-list">
        {observedDecisionItems(draft).map((item) => {
          const key = keyFor(item.source, item.target);
          const selected = item.selected ?? item.moduleName ?? '';
          const decide = (allow: boolean) => mutate((currentDraft) =>
            decideObservedDependency(currentDraft, item, selected, allow),
          );
          return (
            <li key={key} className="builder-card">
              <div>
                <code>{item.source}</code> → <code>{item.target}</code>
              </div>
              <div className="detail">{item.detail}</div>
              {item.evidence && (
                <div className="detail">evidência: {evidenceLine(item.evidence)}</div>
              )}
              {item.options.length > 0 ? (
                <label>
                  Origem ambígua — escolha o módulo
                  <select
                    value={selected}
                    onChange={(event) => mutate((currentDraft) =>
                      setResolution(
                        currentDraft,
                        item.ambiguitySubject ?? '',
                        item.ambiguityDetail ?? '',
                        event.target.value || null,
                      ),
                    )}
                  >
                    <option value="">sem escolha</option>
                    {item.options.map((option) => (
                      <option key={option} value={option}>
                        {option}
                      </option>
                    ))}
                  </select>
                </label>
              ) : (
                <div className="detail">Módulo de origem: {item.moduleName}</div>
              )}
              <div className="actions">
                <button type="button" disabled={!selected} onClick={() => decide(true)}>
                  Permitir
                </button>
                <button type="button" disabled={!selected} onClick={() => decide(false)}>
                  Rejeitar
                </button>
              </div>
            </li>
          );
        })}
      </ul>
      <h3>Ambiguidades</h3>
      {draft.discovered_ambiguities.length === 0 ? (
        <p className="detail">Nenhuma ambiguidade registrada na descoberta.</p>
      ) : (
        <ul className="builder-list">
          {draft.discovered_ambiguities.map((ambiguity) => {
            const resolution = draft.resolved_ambiguities.find(
              (entry) => entry.subject === ambiguity.subject && entry.detail === ambiguity.detail,
            );
            return (
              <li key={`${ambiguity.subject}-${ambiguity.detail}`}>
                <div>
                  {ambiguity.subject}: {ambiguity.detail}
                </div>
                <select
                  value={resolution?.choice ?? ''}
                  onChange={(event) => mutate((currentDraft) =>
                    setResolution(
                      currentDraft,
                      ambiguity.subject,
                      ambiguity.detail,
                      event.target.value || null,
                    ),
                  )}
                >
                  <option value="">sem escolha</option>
                  {ambiguity.options.map((option) => (
                    <option key={option} value={option}>
                      {option}
                    </option>
                  ))}
                </select>
              </li>
            );
          })}
        </ul>
      )}
    </>
  );

  const comparison = () => {
    if (!saveOutcome) {
      return null;
    }
    const observations = observationLines(report, 8);
    const compliance = complianceLines(saveOutcome, 8);
    const waivers = exceptionLines(saveOutcome, 8);
    return (
      <section className="comparison" aria-label="Comparação entre descoberta e conformidade">
        <h3>Depois da gravação</h3>
        <p className="status-success">{savedOutcomeLine(saveOutcome)}</p>
        <div className="comparison-columns">
          <div>
            <h4>Observações da descoberta</h4>
            <p className="detail">Fatos observados, sem classificação de violação.</p>
            {observations.length === 0 ? (
              <p className="detail">Nenhuma observação registrada.</p>
            ) : (
              <ul className="detail">
                {observations.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            )}
          </div>
          <div>
            <h4>Violações e revisões da conformidade</h4>
            <p className="detail">Achados do contrato aprovado pelo usuário.</p>
            {compliance.length === 0 ? (
              <p className="detail">Nenhum achado de conformidade.</p>
            ) : (
              <ul className="detail">
                {compliance.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            )}
          </div>
          <div>
            <h4>Exceções aplicadas</h4>
            <p className="detail">Dispensas ficam visíveis; nenhum achado é ocultado em silêncio.</p>
            {waivers.length === 0 ? (
              <p className="detail">Nenhuma exceção aplicada.</p>
            ) : (
              <ul className="detail">
                {waivers.map((line) => (
                  <li key={line}>{line}</li>
                ))}
              </ul>
            )}
          </div>
        </div>
      </section>
    );
  };

  const reviewStep = () => (
    <>
      {validation === null ? (
        <p className="detail">Valide o rascunho para ver a prévia e os efeitos das regras.</p>
      ) : (
        <>
          <p className={validation.valid ? 'status-success' : 'status-error'}>
            {validationMessage(validation)}
          </p>
          {!validation.valid && (
            <ul className="detail">
              {validation.errors.map((message) => (
                <li key={message}>{message}</li>
              ))}
            </ul>
          )}
        </>
      )}
      {effects !== null && (
        <>
          <h3>Efeitos das regras</h3>
          <p className="detail">{effectsLine(effects)}</p>
          <ul className="detail">
            {effects.notes.map((note) => (
              <li key={note}>{note}</li>
            ))}
          </ul>
        </>
      )}
      <h3>Prévia do contrato</h3>
      {preview === null ? (
        <p className="detail">Prévia indisponível enquanto houver decisões pendentes.</p>
      ) : (
        <pre className="preview">{preview}</pre>
      )}
      {diff !== null && (
        <>
          <h3>Diferenças em auditor.toml</h3>
          <p className="detail">
            {diffSummary(diff)} · {diff.exists ? 'substituição' : 'criação'}
          </p>
          {diff.changed ? (
            <pre className="preview diff">
              {diff.lines
                .map(
                  (line) =>
                    `${diffLinePrefix(line.kind)} ${line.text || '(linha vazia)'}`,
                )
                .join('\n')}
            </pre>
          ) : (
            <p className="detail">O contrato atual já corresponde ao rascunho aprovado.</p>
          )}
        </>
      )}
      {validation?.valid && diff !== null && saveOutcome === null && (
        confirming ? (
          <div className="confirmacao">
            <p>
              <strong>{saveConfirmationText(diff)}</strong>
            </p>
            <p className="hint">
              O núcleo revalidará o rascunho, reabrirá o arquivo gravado e executará a conformidade.
            </p>
            <div className="actions">
              <button type="button" disabled={busy} onClick={confirmSave}>
                {busy ? 'Gravando…' : 'Confirmar gravação'}
              </button>
              <button type="button" disabled={busy} onClick={() => setConfirming(false)}>
                Voltar
              </button>
            </div>
          </div>
        ) : (
          <button type="button" disabled={busy} onClick={() => setConfirming(true)}>
            {diff.exists ? 'Substituir contrato' : 'Criar contrato'}
          </button>
        )
      )}
      {saveError !== null && <p className="status-error">{saveError}</p>}
      {comparison()}
      {saveOutcome === null && (
        <p className="hint">Nenhum arquivo foi alterado até a confirmação final.</p>
      )}
      <button type="button" disabled={busy} onClick={review}>
        {busy ? 'Validando…' : 'Validar rascunho'}
      </button>
    </>
  );

  const stepContent: Record<string, () => ReactNode> = {
    descoberta: discoveryStep,
    escopo: scopeStep,
    organizacao: organizationStep,
    modulos: modulesStep,
    camadas: layersStep,
    dominios: domainsStep,
    regras: rulesStep,
    excecoes: exceptionsStep,
    dependencias: dependenciesStep,
    revisao: reviewStep,
  };

  return (
    <section className="panel wizard" id="painel-builder">
      <h2>Architecture Builder</h2>
      <p className="detail">Raiz: {root}</p>
      <ol className="wizard-steps">
        {BUILDER_STEPS.map((item, index) => (
          <li key={item.id} className={index === step ? 'atual' : undefined}>
            {item.label}
          </li>
        ))}
      </ol>
      <h3>
        Etapa {step + 1} de {BUILDER_STEPS.length} — {current.label}
      </h3>
      <p className="detail">{current.hint}</p>
      {stepContent[current.id]()}
      <div className="actions">
        <button type="button" disabled={step === 0} onClick={() => setStep(previousStep(step))}>
          Voltar
        </button>
        <button
          type="button"
          disabled={step === BUILDER_STEPS.length - 1}
          onClick={() => setStep(nextStep(step))}
        >
          Próxima
        </button>
        <button type="button" onClick={onClose}>
          Fechar
        </button>
      </div>
    </section>
  );
}
