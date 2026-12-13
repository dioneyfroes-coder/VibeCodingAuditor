//! Explicações determinísticas dos achados, produzidas no núcleo.
//!
//! As interfaces apenas apresentam estes textos. Nenhuma dela reavalia regras,
//! atribui severidade ou transforma uma suspeita em conclusão.

use serde::Serialize;

use super::Severity;

/// Classificação orientada a pessoas, derivada da severidade técnica estável.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    /// A regra determinística foi violada com evidência rastreável.
    Confirmed,
    /// Há um sinal estrutural que exige julgamento humano.
    Attention,
    /// O auditor não tinha informação suficiente para decidir.
    NeedsReview,
    /// Informação neutra sobre a execução.
    Info,
}

impl FindingKind {
    /// Valor estável usado em JSON e no histórico.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Attention => "attention",
            Self::NeedsReview => "needs_review",
            Self::Info => "info",
        }
    }

    /// Rótulo curto para a primeira camada da interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Confirmed => "problema comprovado",
            Self::Attention => "ponto de atenção",
            Self::NeedsReview => "precisa de revisão",
            Self::Info => "informação",
        }
    }

    /// Converte a severidade técnica sem criar nova classificação de risco.
    pub fn from_severity(severity: Severity) -> Self {
        match severity {
            Severity::Error => Self::Confirmed,
            Severity::Warning => Self::Attention,
            Severity::NeedsReview => Self::NeedsReview,
            Severity::Info => Self::Info,
        }
    }

    /// Reconstrói a classificação gravada no histórico.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "confirmed" => Some(Self::Confirmed),
            "attention" => Some(Self::Attention),
            "needs_review" => Some(Self::NeedsReview),
            "info" => Some(Self::Info),
            _ => None,
        }
    }
}

/// Camada de explicação acrescentada a um achado técnico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FindingExplanation {
    /// Título sem jargão, apresentado antes do título técnico.
    pub plain_title: String,
    /// Classificação orientada a pessoas.
    pub kind: FindingKind,
    /// Fato observado, resumido sem substituir a evidência.
    pub observed: String,
    /// Interpretação em linguagem comum.
    pub meaning: String,
    /// Consequência possível, sem afirmar impacto não demonstrado.
    pub why_it_matters: String,
    /// Ações curtas e concretas, sem aplicação automática.
    pub next_steps: Vec<String>,
    /// Situações em que o comportamento pode ser intencional.
    pub review_before_changing: String,
    /// Fronteira do que foi e do que não foi verificado.
    pub scope: String,
}

impl FindingExplanation {
    /// Pares rótulo/valor para apresentação textual, na ordem da leitura.
    pub fn presentation_fields(&self) -> Vec<(&'static str, String)> {
        let steps = self
            .next_steps
            .iter()
            .enumerate()
            .map(|(index, step)| format!("{}) {}", index + 1, step))
            .collect::<Vec<_>>()
            .join(" ");
        vec![
            ("classificação", self.kind.label().to_owned()),
            ("título simples", self.plain_title.clone()),
            ("o que encontramos", self.observed.clone()),
            ("o que isso significa", self.meaning.clone()),
            ("por que merece atenção", self.why_it_matters.clone()),
            ("o que fazer agora", steps),
            (
                "quando revisar antes de mudar",
                self.review_before_changing.clone(),
            ),
            ("o que foi verificado", self.scope.clone()),
        ]
    }
}

/// Textos fixos de uma regra. Nenhum campo depende de IA ou de rede.
#[derive(Debug, Clone, Copy)]
struct RuleExplanation {
    rule_id: &'static str,
    plain_title: &'static str,
    observed: &'static str,
    meaning: &'static str,
    why_it_matters: &'static str,
    next_steps: &'static [&'static str],
    review_before_changing: &'static str,
    scope: &'static str,
}

/// Catálogo completo das regras atuais, ordenado por identificador.
const EXPLANATIONS: &[RuleExplanation] = &[
    RuleExplanation {
        rule_id: "checkup.concentration",
        plain_title: "Um arquivo concentra muitas ligações observadas",
        observed: "O mesmo arquivo aparece como destino de três origens ou como origem de três destinos distintos.",
        meaning: "O check-up encontrou um ponto de concentração no grafo observado, mas não sabe se ele é intencional.",
        why_it_matters: "Mudanças nesse arquivo podem alcançar várias partes; um hub de integração também pode ser uma escolha legítima.",
        next_steps: &[
            "Veja as origens e os destinos indicados na evidência.",
            "Se a concentração for deliberada, registre a decisão; se não for, revise o desenho antes de mexer no código.",
        ],
        review_before_changing: "Não conclua que há acoplamento indevido apenas pelo número de ligações.",
        scope: "Mede arquivos no grafo de importações estáticas resolvidas; funções, chamadas dinâmicas e pacotes externos não entram no grau.",
    },
    RuleExplanation {
        rule_id: "checkup.unresolved_local_import",
        plain_title: "Uma importação local não foi encontrada",
        observed: "Um arquivo importa um caminho relativo literal (./ ou ../), mas o analisador não encontrou o arquivo alvo no inventário.",
        meaning: "Pode ser caminho/extensão incorreta, arquivo ausente, ou um caso que depende de configuração/geração não suportada pelo analisador.",
        why_it_matters: "Importações quebradas podem causar falhas em execução/build e também indicam pontos onde a análise estrutural ficou incompleta.",
        next_steps: &[
            "Confirme se o arquivo alvo existe e se o caminho e a extensão estão corretos.",
            "Se o projeto usa alias, geração de código ou resolução em runtime, trate como limite do analisador e documente o caso.",
        ],
        review_before_changing: "Não trate como violação arquitetural sem confirmar; este sinal não usa contrato e não distingue build/runtime específico.",
        scope: "Considera apenas importações locais relativas literais em arquivos analisados (TS/JS/Python). Não cobre imports dinâmicos, aliases não resolvidos ou linguagens sem analisador.",
    },
    RuleExplanation {
        rule_id: "checkup.component_boundary",
        plain_title: "Duas partes do projeto se ligam diretamente apesar de papéis diferentes",
        observed: "Um arquivo de um componente importa diretamente um arquivo interno de outro componente com papel distinto e confiança alta.",
        meaning: "O check-up viu uma ligação direta de código entre apresentação e servidor; a descoberta não sabe se essa fronteira é intencional.",
        why_it_matters: "Dependências diretas entre partes com responsabilidades diferentes podem aumentar o acoplamento e dificultar mudanças isoladas.",
        next_steps: &[
            "Confira a importação indicada e os componentes envolvidos na evidência.",
            "Se a ligação for intencional, registre a decisão; se não, considere mover o trecho para um pacote compartilhado.",
        ],
        review_before_changing: "Isto é uma revisão, não violação: papéis vêm da descoberta determinística e a fronteira não foi declarada em contrato.",
        scope: "Considera apenas importações estáticas resolvidas entre arquivos internos, com papel único e confiança alta nos dois componentes. Componentes compartilhados, papéis ambíguos e relações HTTP ficam fora.",
    },
    RuleExplanation {
        rule_id: "code.duplicated",
        plain_title: "A mesma linha aparece em mais de um arquivo",
        observed: "Uma linha idêntica com pelo menos 40 caracteres foi vista em arquivos diferentes.",
        meaning: "Há repetição textual que pode indicar código copiado.",
        why_it_matters: "Trechos repetidos podem divergir com o tempo; nem toda repetição exige mudança.",
        next_steps: &[
            "Compare os trechos indicados na evidência.",
            "Se fizer sentido, extraia uma função ou constante compartilhada.",
        ],
        review_before_changing: "Linhas de inicialização, imports padrão e texto gerado podem ser iguais sem indicar duplicação real.",
        scope: "Compara apenas linhas exatamente iguais já lidas; não detecta blocos, renomeações ou semântica.",
    },
    RuleExplanation {
        rule_id: "dep.cycle",
        plain_title: "Várias partes formam um ciclo de dependências",
        observed: "As ligações resolvidas formam um caminho que volta ao ponto de partida.",
        meaning: "Mudar uma dessas partes pode propagar efeitos pelas outras.",
        why_it_matters: "Ciclos tendem a dificultar mudanças e testes isolados, mas não provam problema de funcionamento.",
        next_steps: &[
            "Veja as ligações na evidência e decida se o ciclo é aceitável.",
            "Se quiser reduzir, extraia uma parte comum ou inverta uma dependência.",
        ],
        review_before_changing: "Alguns ciclos são escolhas deliberadas; o aviso não é uma ordem de mudança.",
        scope: "Usa somente arestas resolvidas de importações reconhecidas; ligações dinâmicas podem não aparecer.",
    },
    RuleExplanation {
        rule_id: "dep.custom_not_allowed",
        plain_title: "Uma dependência viola uma regra que você declarou",
        observed: "Foi encontrada uma ligação entre partes do projeto que uma regra do contrato proíbe.",
        meaning: "A regra personalizada aprovada no contrato não permite essa ligação.",
        why_it_matters: "A regra existe para proteger uma decisão sua; a ligação pode contrariar essa decisão.",
        next_steps: &[
            "Leia a justificativa da regra no contrato.",
            "Se a ligação fizer sentido, revise a regra de forma explícita; se não fizer, ajuste o código.",
        ],
        review_before_changing: "A regra é declarativa e pode ter sido escrita para um contexto que mudou; nenhum texto foi executado.",
        scope: "Avalia apenas o que o analisador conseguiu resolver; a severidade vem da declaração da regra.",
    },
    RuleExplanation {
        rule_id: "dep.domain_not_allowed",
        plain_title: "Uma parte do projeto depende de outra fora do domínio permitido",
        observed: "Foi encontrada uma ligação entre domínios que o contrato não autoriza.",
        meaning: "A dependência respeita módulos e camadas, mas não a regra de domínio que você declarou.",
        why_it_matters: "Domínios separados costumam representar responsabilidades distintas; a ligação pode cruzar essa fronteira.",
        next_steps: &[
            "Confira os domínios de origem e destino nos detalhes.",
            "Decida se a fronteira faz sentido antes de alterar código ou contrato.",
        ],
        review_before_changing: "Módulo sem domínio declarado gera limitação local, não erro; a conclusão depende do contrato completo.",
        scope: "Aplica a precedência módulo → camada → domínio somente sobre arestas resolvidas.",
    },
    RuleExplanation {
        rule_id: "dep.layer_not_allowed",
        plain_title: "Uma camada depende de outra que o contrato não permite",
        observed: "Foi encontrada uma ligação entre camadas que a política declarada não autoriza.",
        meaning: "A dependência é permitida pelo módulo, mas não pela direção definida entre camadas.",
        why_it_matters: "A direção entre camadas ajuda a controlar o efeito de mudanças; cruzá-la pode tornar a estrutura mais rígida.",
        next_steps: &[
            "Veja as camadas de origem e destino na evidência.",
            "Se a direção estiver errada, ajuste o código; se a política mudou, revise o contrato.",
        ],
        review_before_changing: "Quando o módulo já proíbe a ligação, essa regra não acrescenta segundo erro; a exceção pode ser intencional.",
        scope: "Verifica apenas arestas resolvidas e módulos associados a camadas no contrato.",
    },
    RuleExplanation {
        rule_id: "dep.not_allowed",
        plain_title: "Uma parte do projeto depende de outra que o contrato não permite",
        observed: "Encontramos uma ligação de código entre duas partes que o contrato aprovado não autoriza.",
        meaning: "A estrutura implementada não segue uma das permissões que você declarou.",
        why_it_matters: "Quando dependências mudam de direção sem revisão, alterar uma parte pode exigir mudanças em outras.",
        next_steps: &[
            "Confira a importação indicada na evidência.",
            "Se a dependência fizer sentido, revise o contrato com cuidado; se não fizer, ajuste o código.",
        ],
        review_before_changing: "Pode haver exceção formal ou dependência temporária; o achado não decide por você.",
        scope: "Verifica importações e referências que o analisador conseguiu resolver; código dinâmico e nomes gerados não são concluídos.",
    },
    RuleExplanation {
        rule_id: "dep.unresolved",
        plain_title: "Não foi possível ligar uma importação a uma parte conhecida",
        observed: "Vimos uma importação cujo destino não corresponde a um único módulo declarado.",
        meaning: "O auditor não tem informação suficiente para dizer se essa ligação é permitida.",
        why_it_matters: "Sem essa ligação, a verificação de dependências fica incompleta.",
        next_steps: &[
            "Abra o arquivo e veja se o destino é dinâmico ou gerado.",
            "Se for um módulo real, considere declará-lo no contrato.",
        ],
        review_before_changing: "Não trate como erro confirmado: nomes calculados, aliases e código gerado podem explicar o caso.",
        scope: "A resolução cobre literais reconhecidos nos analisadores de Rust, TypeScript/JavaScript e Python.",
    },
    RuleExplanation {
        rule_id: "file.ambiguous_module",
        plain_title: "Um arquivo parece pertencer a mais de uma parte",
        observed: "O caminho do arquivo corresponde a mais de um módulo declarado no contrato.",
        meaning: "Não há uma única parte do contrato que represente esse arquivo.",
        why_it_matters: "A ligação do arquivo pode ser atribuída à parte errada e mudar o resultado da auditoria.",
        next_steps: &[
            "Veja os caminhos candidatos nos detalhes.",
            "Ajuste os caminhos dos módulos para que cada arquivo tenha um dono claro.",
        ],
        review_before_changing: "Pode haver sobreposição intencional de prefixos; o auditor não escolhe automaticamente.",
        scope: "Compara apenas prefixos declarados; não infere responsabilidade a partir do conteúdo.",
    },
    RuleExplanation {
        rule_id: "file.unmapped",
        plain_title: "Um arquivo de código não está em nenhuma parte declarada",
        observed: "O inventário inclui um arquivo de código que não corresponde ao caminho de nenhum módulo do contrato.",
        meaning: "A arquitetura declarada não explica esse arquivo.",
        why_it_matters: "Pode indicar código fora do desenho acordado, mas também pode ser um arquivo de apoio legítimo.",
        next_steps: &[
            "Abra o arquivo e decida se ele pertence a um módulo.",
            "Se fizer sentido, atualize o contrato com o caminho correto.",
        ],
        review_before_changing: "Arquivos de configuração, scripts e código gerado podem ficar fora dos módulos intencionalmente.",
        scope: "Usa somente caminhos relativos incluídos no inventário; não lê o conteúdo do arquivo para decidir.",
    },
    RuleExplanation {
        rule_id: "module.concentration",
        plain_title: "Uma parte concentra muitas ligações",
        observed: "Um módulo aparece como origem ou destino de pelo menos três ligações distintas.",
        meaning: "Essa parte pode ser um ponto central da estrutura observada.",
        why_it_matters: "Concentração pode aumentar o efeito de mudanças, mas também pode ser um hub legítimo.",
        next_steps: &[
            "Veja se as ligações representam responsabilidade real.",
            "Se fizer sentido, distribua responsabilidades ou documente a escolha.",
        ],
        review_before_changing: "O limite de três ligações é apenas sinal de revisão, não um limiar ótimo universal.",
        scope: "Conta pares origem/destino deduplicados no grafo resolvido; não mede acoplamento semântico.",
    },
    RuleExplanation {
        rule_id: "module.no_files",
        plain_title: "Uma parte declarada no contrato não tem arquivos encontrados",
        observed: "O contrato descreve um módulo que o inventário não preencheu.",
        meaning: "A descrição da arquitetura e os arquivos encontrados não coincidem nesse ponto.",
        why_it_matters: "Pode indicar módulo planejado, caminho errado ou código removido.",
        next_steps: &[
            "Confira o caminho declarado no contrato.",
            "Atualize o contrato se a parte não existir mais.",
        ],
        review_before_changing: "Pode ser um módulo reservado para trabalho futuro.",
        scope: "Compara caminhos do contrato com o inventário incluído; exclusões não são tratadas como arquivo do módulo.",
    },
    RuleExplanation {
        rule_id: "module.unreferenced",
        plain_title: "Uma parte com arquivos não aparece em ligações resolvidas",
        observed: "O módulo tem arquivos incluídos, mas nenhuma ligação resolvida no grafo analisado.",
        meaning: "O auditor não conseguiu ver quem usa essa parte.",
        why_it_matters: "Pode indicar código órfão, mas pode ser usado por chamadas dinâmicas.",
        next_steps: &[
            "Procure chamadas por nome, configuração ou carregamento dinâmico.",
            "Se realmente não for usado, decida com cuidado antes de remover qualquer arquivo.",
        ],
        review_before_changing: "Não conclua que é código morto: integrações e carregamento dinâmico escapam à análise.",
        scope: "Baseado no grafo resolvido de importações estáticas; o projeto não é executado.",
    },
];

/// Identificadores das regras com explicação catalogada nesta versão.
pub const EXPLAINED_RULE_IDS: &[&str] = &[
    "checkup.component_boundary",
    "checkup.concentration",
    "checkup.cycle",
    "checkup.duplicated_block",
    "checkup.unresolved_local_import",
    "code.duplicated",
    "dep.cycle",
    "dep.custom_not_allowed",
    "dep.domain_not_allowed",
    "dep.layer_not_allowed",
    "dep.not_allowed",
    "dep.unresolved",
    "file.ambiguous_module",
    "file.unmapped",
    "module.concentration",
    "module.no_files",
    "module.unreferenced",
];

/// Explicação neutra para regras de versões mais novas que este catálogo.
fn fallback_explanation(severity: Severity) -> FindingExplanation {
    FindingExplanation {
        plain_title: "O auditor encontrou um ponto que merece atenção".to_owned(),
        kind: FindingKind::from_severity(severity),
        observed: "O núcleo emitiu um achado com uma regra ainda não catalogada nesta versão.".to_owned(),
        meaning: "A classificação técnica está preservada, mas falta a explicação específica desta regra.".to_owned(),
        why_it_matters: "Sem a explicação catalogada, a decisão depende de revisão humana.".to_owned(),
        next_steps: vec![
            "Confira a evidência técnica antes de agir.".to_owned(),
            "Se a regra vier de versão mais nova, atualize o auditor.".to_owned(),
        ],
        review_before_changing: "Não transforme este item em conclusão sem consultar a regra de origem.".to_owned(),
        scope: "A identidade e a severidade foram preservadas pelo núcleo.".to_owned(),
    }
}

/// Devolve a explicação determinística de uma regra e severidade.
pub fn explanation_for(rule_id: &str, severity: Severity) -> FindingExplanation {
    let Some(rule) = EXPLANATIONS.iter().find(|entry| entry.rule_id == rule_id) else {
        return fallback_explanation(severity);
    };
    FindingExplanation {
        plain_title: rule.plain_title.to_owned(),
        kind: FindingKind::from_severity(severity),
        observed: rule.observed.to_owned(),
        meaning: rule.meaning.to_owned(),
        why_it_matters: rule.why_it_matters.to_owned(),
        next_steps: rule
            .next_steps
            .iter()
            .map(|step| (*step).to_owned())
            .collect(),
        review_before_changing: rule.review_before_changing.to_owned(),
        scope: rule.scope.to_owned(),
    }
}

/// Acrescenta explicações aos achados que ainda não as possuem.
pub fn explain_findings(findings: &mut [super::Finding]) {
    for finding in findings {
        if finding.explanation.is_none() {
            finding.explanation = Some(explanation_for(&finding.rule_id, finding.severity));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checkup::{
        RULE_CHECKUP_COMPONENT_BOUNDARY, RULE_CHECKUP_CONCENTRATION, RULE_CHECKUP_CYCLE,
        RULE_CHECKUP_DUPLICATED_BLOCK, RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT,
    };
    use crate::rules::{
        RULE_CODE_DUPLICATED, RULE_CUSTOM_NOT_ALLOWED, RULE_DEPENDENCY_CYCLE,
        RULE_DEPENDENCY_NOT_ALLOWED, RULE_DEPENDENCY_UNRESOLVED, RULE_DOMAIN_NOT_ALLOWED,
        RULE_FILE_AMBIGUOUS_MODULE, RULE_FILE_UNMAPPED, RULE_LAYER_NOT_ALLOWED,
        RULE_MODULE_CONCENTRATION, RULE_MODULE_UNREFERENCED, RULE_MODULE_WITHOUT_FILES,
    };

    #[test]
    fn all_current_rules_have_simple_explanations() {
        let rules = [
            RULE_CODE_DUPLICATED,
            RULE_DEPENDENCY_CYCLE,
            RULE_CUSTOM_NOT_ALLOWED,
            RULE_DOMAIN_NOT_ALLOWED,
            RULE_LAYER_NOT_ALLOWED,
            RULE_DEPENDENCY_NOT_ALLOWED,
            RULE_DEPENDENCY_UNRESOLVED,
            RULE_FILE_AMBIGUOUS_MODULE,
            RULE_FILE_UNMAPPED,
            RULE_MODULE_CONCENTRATION,
            RULE_MODULE_WITHOUT_FILES,
            RULE_MODULE_UNREFERENCED,
        ];
        assert_eq!(rules.len(), 12);
        assert_eq!(EXPLAINED_RULE_IDS.len(), rules.len() + 5);
        for rule in rules.iter().copied().chain([
            RULE_CHECKUP_COMPONENT_BOUNDARY,
            RULE_CHECKUP_CONCENTRATION,
            RULE_CHECKUP_CYCLE,
            RULE_CHECKUP_DUPLICATED_BLOCK,
            RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT,
        ]) {
            assert!(
                EXPLAINED_RULE_IDS.contains(&rule),
                "regra sem catálogo: {rule}"
            );
            let explanation = explanation_for(rule, Severity::NeedsReview);
            assert!(!explanation.plain_title.contains("ainda não catalogada"));
            assert!(
                !explanation.next_steps.is_empty(),
                "sem próximo passo: {rule}"
            );
        }
    }

    #[test]
    fn classification_follows_stable_severity_without_new_score() {
        assert_eq!(
            FindingKind::from_severity(Severity::Error),
            FindingKind::Confirmed
        );
        assert_eq!(
            FindingKind::from_severity(Severity::Warning),
            FindingKind::Attention
        );
        assert_eq!(
            FindingKind::from_severity(Severity::NeedsReview),
            FindingKind::NeedsReview
        );
        assert_eq!(
            FindingKind::from_severity(Severity::Info),
            FindingKind::Info
        );
        for kind in [
            FindingKind::Confirmed,
            FindingKind::Attention,
            FindingKind::NeedsReview,
            FindingKind::Info,
        ] {
            assert_eq!(FindingKind::parse(kind.as_str()), Some(kind));
        }
    }

    #[test]
    fn explanations_do_not_overstate_evidence() {
        let forbidden = ["inseguro", "quebrado", "incorreto"];
        for rule in EXPLAINED_RULE_IDS {
            let explanation = explanation_for(rule, Severity::Error);
            let text = format!(
                "{} {} {} {} {} {}",
                explanation.plain_title,
                explanation.observed,
                explanation.meaning,
                explanation.why_it_matters,
                explanation.review_before_changing,
                explanation.scope
            )
            .to_lowercase();
            for word in forbidden {
                assert!(!text.contains(word), "termo exagerado em {rule}: {word}");
            }
        }
    }

    #[test]
    fn presentation_fields_cover_the_person_questions() {
        let explanation = explanation_for(RULE_DEPENDENCY_NOT_ALLOWED, Severity::Error);
        let labels: Vec<_> = explanation
            .presentation_fields()
            .into_iter()
            .map(|(label, _)| label)
            .collect();
        assert_eq!(
            labels,
            vec![
                "classificação",
                "título simples",
                "o que encontramos",
                "o que isso significa",
                "por que merece atenção",
                "o que fazer agora",
                "quando revisar antes de mudar",
                "o que foi verificado",
            ]
        );
    }

    #[test]
    fn unknown_rule_keeps_neutral_fallback() {
        let explanation = explanation_for("regra.futura", Severity::NeedsReview);
        assert_eq!(explanation.kind, FindingKind::NeedsReview);
        assert!(explanation.observed.contains("ainda não catalogada"));
        assert!(
            explanation
                .meaning
                .contains("classificação técnica está preservada")
        );
    }
}
