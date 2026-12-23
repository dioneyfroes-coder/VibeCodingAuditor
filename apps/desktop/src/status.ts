/// Status das ações explícitas da interface.
//!
/// Este módulo apenas descreve o que o núcleo devolveu. Nenhuma regra de
/// auditoria é avaliada aqui e nenhum dado é inventado quando não há resultado.

/// Natureza da mensagem, usada apenas para apresentação.
export type StatusKind = 'success' | 'info' | 'error';

/// Ação que produziu o status.
export type ActionName =
  | 'select'
  | 'audit'
  | 'graph'
  | 'contract'
  | 'record'
  | 'history'
  | 'context'
  | 'builder'
  | 'assisted'
  | 'update';

/// Resultado legível de uma ação, mantido junto à interface.
export interface ActionStatus {
  action: ActionName;
  kind: StatusKind;
  message: string;
}

const KIND_LABELS: Record<StatusKind, string> = {
  success: 'concluído',
  info: 'informação',
  error: 'falha',
};

const ACTION_LABELS: Record<ActionName, string> = {
  select: 'Pasta',
  audit: 'Auditoria',
  graph: 'Mapa',
  contract: 'Contrato',
  record: 'Registro',
  history: 'Histórico',
  context: 'Contexto para IA',
  builder: 'Assistente',
  assisted: 'Análise assistida',
  update: 'Atualização',
};

/// Contagem com flexão portuguesa simples, sem alterar os números recebidos.
function countLabel(count: number, singular: string, plural: string): string {
  return `${count} ${count === 1 ? singular : plural}`;
}

/// Linha única exibida na área de status.
export function statusLine(status: ActionStatus): string {
  if (status.action === 'update') {
    return status.message;
  }
  return `${ACTION_LABELS[status.action]}: ${status.message}`;
}

/// Natureza da mensagem em português, sem alterar o tipo usado pelo helper.
export function statusKindLabel(kind: StatusKind): string {
  return KIND_LABELS[kind];
}

/// Pasta escolhida pelo diálogo nativo.
export function selectionStatus(path: string): ActionStatus {
  return { action: 'select', kind: 'info', message: path };
}

/// Diálogo fechado sem escolha: ainda é uma resposta ao usuário.
export function cancelledSelectionStatus(): ActionStatus {
  return { action: 'select', kind: 'info', message: 'seleção cancelada' };
}

/// Auditoria concluída, com a frase já produzida a partir do relatório.
export function auditStatus(summaryPhrase: string): ActionStatus {
  return { action: 'audit', kind: 'success', message: summaryPhrase };
}

/// Grafo carregado, com as contagens devolvidas pela análise.
export function graphStatus(modules: number, edges: number): ActionStatus {
  return {
    action: 'graph',
    kind: 'success',
    message: `${countLabel(modules, 'módulo', 'módulos')}, ${countLabel(edges, 'ligação', 'ligações')}`,
  };
}

/// Contrato lido para visualização, sem interpretar o conteúdo.
export function contractStatus(text: string): ActionStatus {
  const label = countLabel(text.length, 'caractere', 'caracteres');
  return {
    action: 'contract',
    kind: 'success',
    message: `${label} lido${text.length === 1 ? '' : 's'}`,
  };
}

/// Execução gravada no banco local, com modo explícito quando informado.
export function recordStatus(id: number, mode?: string): ActionStatus {
  const suffix = mode ? ` em modo ${mode}` : '';
  return {
    action: 'record',
    kind: 'success',
    message: `execução #${id} gravada${suffix}`,
  };
}

/// Consulta ao histórico, inclusive quando não há registros.
export function historyStatus(count: number): ActionStatus {
  return count > 0
    ? {
        action: 'history',
        kind: 'success',
        message: `${countLabel(count, 'execução', 'execuções')} no banco`,
      }
    : { action: 'history', kind: 'info', message: 'nenhuma execução registrada' };
}

/// Contexto local preparado ou copiado explicitamente pelo usuário.
export function contextStatus(message: string, kind: StatusKind = 'success'): ActionStatus {
  return { action: 'context', kind, message };
}

/// Estado do assistente: detecção, validação ou falha operacional.
export function builderStatus(message: string, kind: StatusKind = 'info'): ActionStatus {
  return { action: 'builder', kind, message };
}

/// Estado da análise assistida opcional, nunca usado para regras de auditoria.
export function assistedStatus(message: string, kind: StatusKind = 'info'): ActionStatus {
  return { action: 'assisted', kind, message };
}

/// Verificação concluída sem uma versão mais nova no manifesto.
export function updateNoneStatus(): ActionStatus {
  return { action: 'update', kind: 'info', message: 'O aplicativo já está atualizado.' };
}

/// Manifesto assinado apontou uma versão mais nova; a instalação depende de confirmação.
export function updateFoundStatus(version: string): ActionStatus {
  return {
    action: 'update',
    kind: 'info',
    message: `Versão ${version} disponível para instalação.`,
  };
}

/// Usuário decidiu não instalar a atualização oferecida.
export function updateCancelledStatus(): ActionStatus {
  return { action: 'update', kind: 'info', message: 'Instalação da atualização cancelada.' };
}

/// Instalação concluída; no Windows o próprio instalador encerra o aplicativo.
export function updateInstalledStatus(version: string): ActionStatus {
  return {
    action: 'update',
    kind: 'success',
    message: `Versão ${version} instalada. No Windows, abra o aplicativo novamente.`,
  };
}

/// Falha operacional, preservando a mensagem recebida do núcleo.
export function errorStatus(action: ActionName, failure: unknown): ActionStatus {
  return { action, kind: 'error', message: String(failure) };
}
