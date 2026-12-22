pub mod adapter;
pub mod analysis;
pub mod config;
pub mod request;
pub mod response;

pub use adapter::{AiError, LocalChatAdapter, SendAuthorization};
pub use analysis::{
    AI_ANALYSIS_SCHEMA_VERSION, AiAnalysisTask, AiAnalysisValidationError, AiClaim,
    AiContextualAnalysis, AiSource, AssistedAnalysis, parse_and_validate_analysis,
};
pub use config::{AiConfigError, AiProviderConfig};
pub use request::{
    AI_SCHEMA_VERSION, AiBuildError, AiEvidence, AiEvidenceKind, AiRequest, AiTask,
    CONTEXTUAL_SCHEMA_INSTRUCTION, SYSTEM_PROMPT, build_checkup_request, build_discovery_request,
    build_request,
};
pub use response::{AiCitation, AiConfidence, AiResponse, AiValidationError, parse_and_validate};
