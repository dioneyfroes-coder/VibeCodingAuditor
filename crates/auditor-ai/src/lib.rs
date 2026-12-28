pub mod adapter;
pub mod analysis;
pub mod builder_suggestion;
pub mod config;
pub mod request;
pub mod response;

pub use adapter::{AiError, LocalChatAdapter, SendAuthorization};
pub use analysis::{
    AI_ANALYSIS_SCHEMA_VERSION, AiAnalysisTask, AiAnalysisValidationError, AiClaim,
    AiContextualAnalysis, AiSource, AssistedAnalysis, parse_and_validate_analysis,
};
pub use builder_suggestion::{
    AiBuilderSuggestion, AssistedBuilderSuggestion, BUILDER_PROFILES,
    BUILDER_SUGGESTION_SCHEMA_VERSION, parse_and_validate_builder_suggestion,
};
pub use config::{AiConfigError, AiProviderConfig};
pub use request::{
    AI_PROMPT_VERSION, AI_SCHEMA_VERSION, AiBuildError, AiEvidence, AiEvidenceKind, AiRequest,
    AiTask, BUILDER_SUGGESTION_SCHEMA_INSTRUCTION, CONTEXTUAL_SCHEMA_INSTRUCTION, SYSTEM_PROMPT,
    build_checkup_request, build_discovery_request, build_request,
};
pub use response::{AiCitation, AiConfidence, AiResponse, AiValidationError, parse_and_validate};
