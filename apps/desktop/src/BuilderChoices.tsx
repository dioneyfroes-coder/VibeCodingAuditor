/// Primeira pergunta do assistente, em linguagem comum.
///
/// A escolha apenas seleciona um perfil suportado pelo núcleo; nenhuma regra ou
/// direção é recalculada aqui e nada é gravado neste componente.

import { BUILDER_CHOICES, type BuilderChoiceId } from './builderFlow.js';

interface BuilderChoicesProps {
  selected: BuilderChoiceId;
  onSelect: (id: BuilderChoiceId) => void;
}

export default function BuilderChoices({ selected, onSelect }: BuilderChoicesProps) {
  return (
    <fieldset className="builder-choices">
      <legend>O que você quer entender primeiro?</legend>
      {BUILDER_CHOICES.map((choice) => (
        <label key={choice.id} className="choice builder-choice">
          <input
            type="radio"
            name="intencao-arquitetura"
            checked={selected === choice.id}
            onChange={() => onSelect(choice.id)}
          />
          <span>
            <strong>{choice.label}</strong>
            <span className="detail">{choice.description}</span>
            <span className="detail exemplo">{choice.example}</span>
          </span>
        </label>
      ))}
    </fieldset>
  );
}
