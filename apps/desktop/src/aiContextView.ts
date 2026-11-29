/// Apresentação da ação de copiar contexto para IA.
///
/// O texto copiado é produzido pelo núcleo. Aqui há apenas rótulos, avisos e a
/// cópia local explícita: nenhuma regra é avaliada e nenhum serviço é contatado.

/// Aviso curto mostrado antes da revisão do texto.
export const CONTEXT_PRIVACY_NOTICE =
  'Texto gerado no seu computador, a partir deste relatório. Revise antes de copiar: nada é enviado automaticamente e segredos óbvios são mascarados.';

/// Nome legível do destino do contexto, sem interpretar o achado.
export function contextTargetLabel(id: string | null): string {
  return id === null ? 'resumo do relatório' : `achado ${id}`;
}

/// Estado da cópia, devolvido sempre ao usuário.
export function contextFeedback(copied: boolean, busy: boolean): string {
  if (busy) {
    return 'Preparando o texto localmente…';
  }
  return copied
    ? 'Contexto copiado. Confira o destino antes de enviar; a decisão continua sua.'
    : 'Você pode editar o texto antes de copiar. Nenhum envio foi feito.';
}

/// Copia o texto revisado para a área de transferência do sistema.
///
/// Usa a API do navegador quando disponível e mantém um caminho alternativo
/// para WebViews que não a expõem. Nenhuma dependência externa é necessária.
export async function copyText(text: string): Promise<void> {
  const clipboard = typeof navigator === 'undefined' ? undefined : navigator.clipboard;
  if (clipboard?.writeText) {
    try {
      await clipboard.writeText(text);
      return;
    } catch {
      // Alguns WebViews negam a API mesmo após clique: tentar o caminho local.
    }
  }

  if (typeof document === 'undefined') {
    throw new Error('área de transferência indisponível neste ambiente');
  }
  const area = document.createElement('textarea');
  area.value = text;
  area.setAttribute('readonly', '');
  area.style.position = 'fixed';
  area.style.opacity = '0';
  document.body.appendChild(area);
  try {
    area.select();
    if (!document.execCommand('copy')) {
      throw new Error('cópia não autorizada pela janela');
    }
  } finally {
    area.remove();
  }
}
