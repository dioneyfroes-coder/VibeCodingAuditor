import { invoke } from '@tauri-apps/api/core';

import { useEffect, useState, type ReactNode } from 'react';



import BuilderChoices from './BuilderChoices.js';
import BuilderSuggestionPanel from './BuilderSuggestionPanel.js';
import type { AiProviderConfig } from './assistedAnalysis.js';

import {

  addDraftDomain,

  addDraftException,

  addDraftLayer,

  addDraftModule,

  addDraftRule,

  choiceForProfile,

  complianceLines,

  decideObservedDependency,
  dependencyDecisionCounts,
  filterObservedDependencyItems,
  groupObservedDependencyItems,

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

  stepsForProfile,

  toggleLayerModule,

  updateDraftDomain,

  updateDraftException,

  updateDraftLayer,

  updateDraftModule,

  updateDraftRule,

  validationIssueLink,
  validationMessage,

  warningText,
  dependencyDecisionLabel,
  dependencyDecisionState,

  type BuilderChoiceId,

  type ContractDiff,

  type ContractDraft,

  type DiscoveryReport,

  type DraftEffects,

  type DraftLayer,

  type ProjectRunStatus,

  type SaveOutcome,

  type ValidationResult,
  type DependencyDecisionFilter,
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
  const [aiConfig, setAiConfig] = useState<AiProviderConfig>({
    endpoint: 'http://127.0.0.1:11434/v1/chat/completions',
    model: '',
    timeout_ms: 15000,
    max_context_bytes: 262144,
  });
  const [dependencyFilter, setDependencyFilter] = useState('');
  const [dependencyDecisionFilter, setDependencyDecisionFilter] = useState<DependencyDecisionFilter>('all');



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

        invoke<AiProviderConfig>('ai_provider_defaults')
          .then((defaults) => { if (active) { setAiConfig(defaults); } })
          .catch(() => { /* Mantém os padrões locais exibidos. */ });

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



  const steps = stepsForProfile(draft.profile);

  const stepIndex = Math.min(step, steps.length - 1);

  const current = steps[stepIndex];

  const keyFor = (source: string, target: string) => `${source}->${target}`;



  const discoveryStep = () => {

    const candidates = report?.candidates;

    const moduleCount = candidates?.candidate_modules.length ?? 0;

    const dependencyCount = candidates?.observed_dependencies.length ?? 0;

    const languageCount = candidates?.languages.length ?? 0;

    const attentionCount =

      (candidates?.ambiguities.length ?? 0) + (candidates?.limitations.length ?? 0);

    return (

      <>

        <p className="detail">

          Esta aba mostra apenas o que o programa encontrou. Nada aqui vira regra ou aprovação

          automaticamente; as decisões ficam nas próximas etapas.

        </p>

        <ul className="builder-summary">

          <li>

            <strong>{moduleCount}</strong> módulo(s) candidato(s)

          </li>

          <li>

            <strong>{dependencyCount}</strong> relação(ões) observada(s)

          </li>

          <li>

            <strong>{languageCount}</strong> linguagem(ns) com analisador

          </li>

          <li>

            <strong>{attentionCount}</strong> ponto(s) de atenção

          </li>

        </ul>

        <details className="builder-details">

          <summary>Módulos candidatos ({moduleCount})</summary>

          {moduleCount > 0 ? (

            <ul className="builder-list">

              {candidates?.candidate_modules.map((candidate) => (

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

        </details>

        <details className="builder-details">

          <summary>Relações observadas ({dependencyCount})</summary>

          {dependencyCount > 0 ? (

            <ul className="builder-list">

              {candidates?.observed_dependencies.map((dependency) => (

                <li key={keyFor(dependency.source, dependency.target)}>

                  <code>{dependency.source}</code> → <code>{dependency.target}</code> [

                  {dependency.resolution}]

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

        </details>

        <details className="builder-details">

          <summary>Cobertura por linguagem ({languageCount})</summary>

          {languageCount > 0 ? (

            <ul className="detail">

              {candidates?.languages.map((language) => (

                <li key={language.extension}>

                  {language.extension}: {language.files} arquivo(s) ·{' '}

                  {language.analyzer ?? 'sem analisador'}

                </li>

              ))}

            </ul>

          ) : (

            <p className="detail">Nenhum arquivo com analisador conhecido.</p>

          )}

        </details>

        <details className="builder-details">

          <summary>Ambiguidades e limitações ({attentionCount})</summary>

          <ul className="detail">

            {(candidates?.ambiguities ?? []).map((ambiguity) => (

              <li key={`${ambiguity.subject}-${ambiguity.detail}`}>

                {ambiguity.subject}: {ambiguity.detail}

              </li>

            ))}

            {(candidates?.limitations ?? []).map((limitation) => (

              <li key={limitation}>{limitation}</li>

            ))}

          </ul>

        </details>

        {draft.pending_decisions.length > 0 && (

          <p className="detail">

            {draft.pending_decisions.length} decisão(ões) pendente(s) registrada(s) no rascunho.

          </p>

        )}

      </>

    );

  };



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

        Escolha como o projeto será dividido. A opção define a proposta inicial de camadas; nada

        é gravado até a confirmação final.

      </p>

      <BuilderChoices selected={choiceId} onSelect={chooseSimple} />

      <BuilderSuggestionPanel
        root={root}
        config={aiConfig}
        onStatus={onStatus}
        onApply={(profile) => {
          setChoiceId(choiceForProfile(profile));
          void chooseProfile(profile);
        }}
      />

      <section className="builder-explain">

        <h4>Módulo e camada: qual é a diferença?</h4>

        <p>

          <strong>Módulo</strong> é uma parte do projeto, como uma pasta ou pacote com uma

          responsabilidade própria. <strong>Camada</strong> é um grupo de módulos que obedece à

          mesma direção de dependência.

        </p>

        <p>

          Um exemplo comum é <code>interface</code> → <code>aplicação</code> →{' '}

          <code>núcleo</code>: a interface pode usar a aplicação, que pode usar o núcleo, mas o

          núcleo não deve depender da interface.

        </p>

      </section>

      <p className="detail">

        Estilo atual: <code>{draft.style}</code>. Perfis em camadas gravam{' '}

        <code>architecture.layers</code>; a estrutura básica não cria camadas obrigatórias.

      </p>

    </>

  );



  const modulesStep = () => (

    <>

      <p className="detail">

        Módulos são as partes do projeto. Cada um tem um nome, um caminho de arquivos e uma

        responsabilidade em texto livre. Confirme os módulos sugeridos pela descoberta ou ajuste

        os que não representam uma parte real.

      </p>

      {draft.profile !== 'modular_monolith' && (

        <p className="detail">

          Na próxima aba, estes módulos serão agrupados em camadas.

        </p>

      )}

      {draft.modules.length === 0 ? (

        <div className="builder-empty">

          <p className="detail">Nenhum módulo no rascunho.</p>

          <button type="button" onClick={() => setStep(0)}>

            Ir para a descoberta

          </button>

        </div>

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

                  Caminho dos arquivos (path)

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

                Confirmar que este módulo faz parte da arquitetura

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

      return null;

    }

    return (

      <>

        <p className="detail">

          Camadas agrupam módulos e definem quais grupos podem depender de quais. Exemplo:{' '}

          <code>interface</code> pode usar <code>aplicação</code>, que pode usar{' '}

          <code>núcleo</code>. Um módulo pode ficar em uma camada e uma dependência fora das

          permissões vira um achado na auditoria.

        </p>

        {draft.modules.length === 0 && (

          <p className="detail">Nenhum módulo para agrupar. Volte à aba Módulos.</p>

        )}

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

                <legend>Módulos nesta camada</legend>

                <p className="detail">

                  Marque os módulos que pertencem a <strong>{layer.name}</strong>.

                </p>

                {draft.modules.length === 0 ? (

                  <p className="detail">Nenhum módulo disponível.</p>

                ) : (

                  draft.modules.map((module) => (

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

                  ))

                )}

              </fieldset>

              <label>

                Esta camada pode usar (uma camada por linha)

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

              <p className="detail">

                Use os nomes exatos das camadas. Deixar em branco não libera dependências.

              </p>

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

        Domínios são áreas de negócio opcionais, como <code>vendas</code> ou{' '}

        <code>catálogo</code>. Eles não substituem o núcleo técnico da aplicação: o núcleo é

        representado por módulos e camadas. Use domínios somente se quiser separar áreas e

        controlar dependências entre elas.

      </p>

      <p className="detail">

        Um módulo pertence a no máximo um domínio. Se não precisar desse recorte, pode deixar a

        lista vazia e seguir.

      </p>

      {draft.domains.length === 0 && <p className="detail">Nenhum domínio declarado.</p>}

      <ul className="builder-list">

        {draft.domains.map((domain) => (

          <li key={domain.name} className="builder-card">

            <label>

              Nome do domínio

              <input

                value={domain.name}

                onChange={(event) => mutate((current) =>

                  updateDraftDomain(current, domain.name, { name: event.target.value }),

                )}

              />

            </label>

            <label>

              Módulos do domínio (separados por vírgula)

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

              Domínios que este pode usar (separados por vírgula)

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



  const dependenciesStep = () => {
    const items = observedDecisionItems(draft);
    const filtered = filterObservedDependencyItems(draft, items, dependencyFilter, dependencyDecisionFilter);
    const counts = dependencyDecisionCounts(draft, items);
    const groups = groupObservedDependencyItems(draft, filtered);

    return (
      <>
        <p className="hint">{warningText()}</p>
        <p className="detail">
          A validação do rascunho acontece na etapa <strong>Revisão</strong> (botão "Validar rascunho"). Quando você clica em <strong>Permitir</strong> ou <strong>Rejeitar</strong>, a decisão é gravada no rascunho e o estado abaixo muda.
        </p>
        {items.length === 0 && (
          <p className="detail">Nenhuma relação observada; dependências podem ser digitadas nos módulos.</p>
        )}
        {items.length > 0 && (
          <>
            <ul className="builder-summary" aria-label="Resumo das decisões de dependência">
              <li><strong>{counts.total}</strong> observadas</li>
              <li><strong>{counts.pending}</strong> pendentes</li>
              <li><strong>{counts.allowed}</strong> permitidas</li>
              <li><strong>{counts.rejected}</strong> rejeitadas</li>
            </ul>
            <div className="builder-grid">
              <label>
                Filtrar relações
                <input
                  value={dependencyFilter}
                  onChange={(event) => setDependencyFilter(event.target.value)}
                  placeholder="módulo, arquivo, dependência, detalhe ou estado"
                />
              </label>
              <label>
                Mostrar
                <select value={dependencyDecisionFilter} onChange={(event) => setDependencyDecisionFilter(event.target.value as DependencyDecisionFilter)}>
                  <option value="all">Todas</option>
                  <option value="pending">Pendentes</option>
                  <option value="allowed">Permitidas</option>
                  <option value="rejected">Rejeitadas</option>
                </select>
              </label>
              <p className="detail">
                {counts.total - counts.pending} de {counts.total} com decisão registrada.
                {(dependencyFilter.trim() || dependencyDecisionFilter !== 'all') ? ` Exibindo ${filtered.length}.` : ''}
              </p>
            </div>
          </>
        )}
        {items.length > 0 && filtered.length === 0 && (
          <p className="detail">Nenhuma relação corresponde ao filtro atual.</p>
        )}
        {groups.map((group) => (
          <details key={group.key} className="builder-details" open={group.counts.pending > 0}>
            <summary>
              {group.label} — {group.counts.pending} pendente(s), {group.counts.allowed} permitida(s), {group.counts.rejected} rejeitada(s)
            </summary>
            <ul className="builder-list">
              {group.items.map((item) => {
            const key = keyFor(item.source, item.target);
            const selected = item.selected ?? item.moduleName ?? '';
            const state = dependencyDecisionState(draft, item, selected);
            const decide = (allow: boolean) =>
              mutate((currentDraft) => decideObservedDependency(currentDraft, item, selected, allow));
            return (
              <li key={key} className="builder-card">
                <div>
                  <code>{item.source}</code> {'->'} <code>{item.target}</code>
                </div>
                <div className="detail">{item.detail}</div>
                {item.evidence && <div className="detail">evidência: {evidenceLine(item.evidence)}</div>}
                {item.options.length > 0 ? (
                  <label>
                    Origem ambígua — escolha o módulo
                    <select
                      value={selected}
                      onChange={(event) =>
                        mutate((currentDraft) =>
                          setResolution(
                            currentDraft,
                            item.ambiguitySubject ?? '',
                            item.ambiguityDetail ?? '',
                            event.target.value || null,
                          ),
                        )
                      }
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
                <div className="detail">
                  Decisão atual: <strong>{dependencyDecisionLabel(state)}</strong>
                </div>
                <div className="actions">
                  <button
                    type="button"
                    className={state === 'allowed' ? 'ativo' : undefined}
                    aria-pressed={state === 'allowed'}
                    disabled={!selected}
                    onClick={() => decide(true)}
                  >
                    Permitir
                  </button>
                  <button
                    type="button"
                    className={state === 'rejected' ? 'ativo' : undefined}
                    aria-pressed={state === 'rejected'}
                    disabled={!selected}
                    onClick={() => decide(false)}
                  >
                    Rejeitar
                  </button>
                </div>
              </li>
            );
          })}
            </ul>
          </details>
        ))}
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
                    onChange={(event) =>
                      mutate((currentDraft) =>
                        setResolution(
                          currentDraft,
                          ambiguity.subject,
                          ambiguity.detail,
                          event.target.value || null,
                        ),
                      )
                    }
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
  };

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
            <>
              <p className="detail">
                O núcleo apontou o que falta. Use o botão ao lado para abrir a etapa provável.
              </p>
                            <ul className="detail">
                {(validation.issues && validation.issues.length > 0 ? validation.issues : validation.errors.map((message) => ({ message }))).map((issue, index) => {
                  const message = issue.message;
                  const link = validationIssueLink(message, 'code' in issue ? (issue as any) : undefined);
                  const stepIndexForLink = link ? steps.findIndex((item) => item.id === link.step) : -1;
                  return (
                    <li key={`${message}-${index}`}>
                      <div>{message}</div>
                      {'code' in issue && (issue as any).code && <div className="detail">Código: <code>{String((issue as any).code)}</code></div>}
                      {link && stepIndexForLink >= 0 && stepIndexForLink !== stepIndex && (
                        <button type="button" onClick={() => setStep(stepIndexForLink)}>
                          {link.label}
                        </button>
                      )}
                    </li>
                  );
                })}
              </ul>
            </>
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

        {steps.map((item, index) => (

          <li

            key={item.id}

            className={index === stepIndex ? 'atual' : undefined}

            aria-current={index === stepIndex ? 'step' : undefined}

          >

            {item.label}

          </li>

        ))}

      </ol>

      <h3>

        Etapa {stepIndex + 1} de {steps.length} — {current.label}

      </h3>

      <p className="detail">{current.hint}</p>

      {stepContent[current.id]()}

      <div className="wizard-nav">

        <div className="actions">

          <button

            type="button"

            disabled={stepIndex === 0}

            onClick={() => setStep(previousStep(stepIndex))}

          >

            Voltar

          </button>

          {stepIndex < steps.length - 1 ? (

            <button type="button" onClick={() => setStep(nextStep(stepIndex))}>

              Próxima

            </button>

          ) : (

            <button type="button" disabled={busy} onClick={review}>

              {busy ? 'Validando…' : 'Validar rascunho'}

            </button>

          )}

        </div>

        <button type="button" className="wizard-close" onClick={onClose}>

          Fechar

        </button>

      </div>

    </section>

  );

}

