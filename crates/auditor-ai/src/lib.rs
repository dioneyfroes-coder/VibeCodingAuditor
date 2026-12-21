//! Adaptador opcional de IA, separado do núcleo determinístico.
//!
//! O núcleo continua sem cliente HTTP e sem modelo. Este crate constrói pedidos
//! a partir de relatórios já calculados, valida respostas e concentra a única
//! fronteira de rede permitida no MVP: um serviço de chat em loopback.
//!
//! Nenhuma requisição acontece sem `SendAuthorization::explicit()`.

pub mod adapter;
pub mod config;
pub mod request;
pub mod response;

pub use adapter::{AiError, LocalChatAdapter, SendAuthorization};
pub use config::{AiConfigError, AiProviderConfig};
pub use request::{
    AiBuildError, AiEvidence, AiEvidenceKind, AiRequest, SYSTEM_PROMPT, build_request,
};
pub use response::{AiCitation, AiConfidence, AiResponse, AiValidationError, parse_and_validate};
