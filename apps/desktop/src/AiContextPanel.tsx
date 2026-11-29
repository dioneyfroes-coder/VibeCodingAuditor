/// Texto revisável antes de qualquer cópia manual para uma IA.
///
/// O conteúdo vem do comando `ai_context`, que delega ao núcleo. Esta tela não
/// gera regras, não decide severidades e não inicia envio algum.

import { CONTEXT_PRIVACY_NOTICE, contextFeedback } from './aiContextView.js';

interface AiContextPanelProps {
  text: string;
  target: string;
  copied: boolean;
  busy: boolean;
  onTextChange: (value: string) => void;
  onCopy: () => void;
  onClose: () => void;
}

export default function AiContextPanel({
  text,
  target,
  copied,
  busy,
  onTextChange,
  onCopy,
  onClose,
}: AiContextPanelProps) {
  return (
    <section className="detalhe-bloco contexto-ia" aria-label="Contexto para IA">
      <h3>Contexto para IA — {target}</h3>
      <p className="detail">{CONTEXT_PRIVACY_NOTICE}</p>
      <label htmlFor="contexto-ia-texto">Texto para revisar</label>
      <textarea
        id="contexto-ia-texto"
        className="contexto-ia-texto"
        rows={12}
        value={text}
        onChange={(event) => onTextChange(event.target.value)}
      />
      <p className="detail" role="status" aria-live="polite">
        {contextFeedback(copied, busy)}
      </p>
      <div className="actions">
        <button type="button" onClick={onCopy} disabled={busy}>
          Copiar texto revisado
        </button>
        <button type="button" className="secundario" onClick={onClose}>
          Fechar
        </button>
      </div>
    </section>
  );
}
