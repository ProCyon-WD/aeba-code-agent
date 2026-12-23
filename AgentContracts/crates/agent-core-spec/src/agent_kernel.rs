//! Durable execution identities, facts and host port contracts.

use crate::{SubjectId, id_type};
use serde::{Deserialize, Serialize};
use std::fmt;

mod execution;
mod facts;
pub use execution::*;
pub use facts::*;

id_type!(RunId);
id_type!(CallId);
id_type!(SegmentId);
id_type!(AttemptId);
id_type!(FactId);
id_type!(OperationId);
id_type!(GrantId);
id_type!(PermitId);

/// Stable machine-readable error categories for the candidate kernel contracts.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KernelErrorCode {
    /// The request violates the input contract.
    InvalidInput,
    /// The requested execution limits are invalid.
    InvalidRunLimits,
    /// The provider and consumer contracts are incompatible.
    IncompatibleService,
    /// No overlapping minor contract version exists.
    NoCompatibleMinor,
    /// No compatible schema version exists.
    NoCompatibleSchema,
    /// The requested schema version is unsupported.
    SchemaUnsupported,
    /// The dependency has not reached a usable state.
    NotReady,
    /// The caller holds a superseded fence.
    StaleRun,
    /// The expected revision differs from committed state.
    RevisionConflict,
    /// An operation identity was reused with different content.
    IdempotencyConflict,
    /// The transaction outcome requires a receipt query.
    CommitUnknown,
    /// The prepared model call has already been dispatched.
    CallAlreadyDispatched,
    /// Arguments differ from the frozen preparation.
    ArgumentsChanged,
    /// A prepared resource binding changed.
    BindingChanged,
    /// The immutable run binding changed.
    RunBindingChanged,
    /// The authenticated subject differs from the bound subject.
    SubjectChanged,
    /// The call has no approved authorization.
    CallNotApproved,
    /// The referenced grant does not exist.
    GrantNotFound,
    /// The grant is ineligible for this call.
    GrantNotEligible,
    /// The grant deadline elapsed.
    GrantExpired,
    /// The grant was revoked before consumption.
    GrantRevoked,
    /// The grant has already been consumed.
    GrantConsumed,
    /// The execution permit fails validation.
    PermitInvalid,
    /// The execution permit was already accepted.
    PermitConsumed,
    /// Human approval has not settled.
    ApprovalPending,
    /// Human approval was denied.
    ApprovalDenied,
    /// The approval provider is unavailable.
    ApprovalUnavailable,
    /// The authorization policy provider is unavailable.
    PolicyUnavailable,
    /// The final encoded request differs from its accepted digest.
    ModelRequestChanged,
    /// Committed facts do not satisfy the pre-send barrier.
    BarrierUnsatisfied,
    /// Unresolved tool outcomes prevent model dispatch.
    BarrierNeedsReconciliation,
    /// Context assembly violated committed history constraints.
    ContextContractViolation,
    /// A trustworthy execution receipt is unavailable.
    ReceiptUnavailable,
    /// The durable event journal is unavailable.
    JournalUnavailable,
    /// Required pre-send audit acceptance is unavailable.
    AuditUnavailable,
    /// A publication identity was reused with different content.
    PublishKeyConflict,
    /// The requested publication window is no longer retained.
    PublishWindowExpired,
    /// The publication was rejected by a host write filter before persisting.
    PublicationFiltered,
    /// The requested run does not exist.
    RunNotFound,
    /// The requested run has already terminated.
    RunTerminated,
    /// A required dependency is unavailable.
    Unavailable,
    /// A required resource cannot be allocated.
    ResourceExhausted,
    /// The configured execution budget is exhausted.
    BudgetExceeded,
    /// The bounded admission queue is full.
    QueueFull,
    /// The explicit operation deadline elapsed.
    DeadlineExceeded,
    /// Cancellation stopped the operation.
    Cancelled,
    /// An internal invariant or infrastructure operation failed.
    Internal,
}

impl KernelErrorCode {
    /// Every stable category, used to test and register the complete error surface.
    pub const ALL: &'static [Self] = &[
        Self::InvalidInput,
        Self::InvalidRunLimits,
        Self::IncompatibleService,
        Self::NoCompatibleMinor,
        Self::NoCompatibleSchema,
        Self::SchemaUnsupported,
        Self::NotReady,
        Self::StaleRun,
        Self::RevisionConflict,
        Self::IdempotencyConflict,
        Self::CommitUnknown,
        Self::CallAlreadyDispatched,
        Self::ArgumentsChanged,
        Self::BindingChanged,
        Self::RunBindingChanged,
        Self::SubjectChanged,
        Self::CallNotApproved,
        Self::GrantNotFound,
        Self::GrantNotEligible,
        Self::GrantExpired,
        Self::GrantRevoked,
        Self::GrantConsumed,
        Self::PermitInvalid,
        Self::PermitConsumed,
        Self::ApprovalPending,
        Self::ApprovalDenied,
        Self::ApprovalUnavailable,
        Self::PolicyUnavailable,
        Self::ModelRequestChanged,
        Self::BarrierUnsatisfied,
        Self::BarrierNeedsReconciliation,
        Self::ContextContractViolation,
        Self::ReceiptUnavailable,
        Self::JournalUnavailable,
        Self::AuditUnavailable,
        Self::PublishKeyConflict,
        Self::PublishWindowExpired,
        Self::PublicationFiltered,
        Self::RunNotFound,
        Self::RunTerminated,
        Self::Unavailable,
        Self::ResourceExhausted,
        Self::BudgetExceeded,
        Self::QueueFull,
        Self::DeadlineExceeded,
        Self::Cancelled,
        Self::Internal,
    ];
}

/// A retry hint never grants permission to bypass a gate or barrier.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryHint {
    /// A retry is allowed after the caller checks current state.
    Retryable,
    /// The request must not be retried automatically.
    NotRetryable,
    /// Query the original receipt before deciding whether to retry.
    QueryFirst,
    /// Reconcile unresolved side effects before further execution.
    ReconcileFirst,
}

/// Transport-neutral error used by the candidate AgentKernel contracts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct KernelError {
    /// Stable machine-readable error category.
    pub code: KernelErrorCode,
    /// Diagnostic description without secret request content.
    pub message: String,
    /// Version of this serialized contract.
    pub schema_version: u32,
    /// Owning execution attempt identity, when available.
    pub run_id: Option<RunId>,
    /// Associated tool call identity, when applicable.
    pub call_id: Option<CallId>,
    /// Required recovery action before a possible retry.
    pub retry_hint: Option<RetryHint>,
}

impl KernelError {
    /// Creates an error with the current schema and no optional context.
    pub fn new(code: KernelErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            schema_version: 1,
            run_id: None,
            call_id: None,
            retry_hint: None,
        }
    }
}

impl fmt::Display for KernelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for KernelError {}

/// Digest algorithms supported by the candidate contracts.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DigestAlgorithm {
    #[serde(rename = "sha256-rfc8785")]
    /// SHA-256 over canonical JSON using the registered domain envelope.
    Sha256Rfc8785,
    #[serde(rename = "sha256")]
    /// SHA-256 over raw bytes.
    Sha256,
}

/// A digest keeps the same lowercase hexadecimal form in memory and on the wire.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Digest {
    /// Registered digest algorithm.
    pub algorithm: DigestAlgorithm,
    /// Encoded digest value.
    pub value: String,
}

impl Digest {
    /// Creates a digest after validating its canonical 64-character hexadecimal form.
    pub fn new(algorithm: DigestAlgorithm, value: impl Into<String>) -> Result<Self, KernelError> {
        let digest = Self {
            algorithm,
            value: value.into(),
        };
        digest.validate()?;
        Ok(digest)
    }

    /// Validates the canonical digest representation without computing a digest.
    pub fn validate(&self) -> Result<(), KernelError> {
        let valid = self.value.len() == 64
            && self
                .value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        if !valid {
            return Err(KernelError::new(
                KernelErrorCode::InvalidInput,
                "digest must contain exactly 64 lowercase hexadecimal characters",
            ));
        }
        Ok(())
    }
}

/// A caller identity expressed without exposing credentials or host-specific objects.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SubjectRef {
    /// Host-defined subject category.
    pub subject_kind: String,
    /// Authenticated subject identity.
    pub subject_id: SubjectId,
}

/// Run-level limits. At least one of turns or total time must be finite.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RunLimits {
    /// Optional maximum number of model iterations.
    pub max_turns: Option<u64>,
    /// Optional total token budget.
    pub max_total_tokens: Option<u64>,
    /// Optional elapsed execution budget in milliseconds.
    pub total_time_ms: Option<u64>,
}

impl RunLimits {
    /// Rejects zero limits and configurations without a turn or time bound.
    pub fn validate(&self) -> Result<(), KernelError> {
        for value in [self.max_turns, self.max_total_tokens, self.total_time_ms]
            .into_iter()
            .flatten()
        {
            if value == 0 {
                return Err(KernelError::new(
                    KernelErrorCode::InvalidRunLimits,
                    "run limits must not contain zero",
                ));
            }
        }
        if self.max_turns.is_none() && self.total_time_ms.is_none() {
            return Err(KernelError::new(
                KernelErrorCode::InvalidRunLimits,
                "max_turns or total_time_ms is required",
            ));
        }
        Ok(())
    }
}

/// Logical and resolved model identities captured for one Run.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelBinding {
    /// Host-selected logical model identity.
    pub logical: crate::ModelRef,
    /// Provider identity fixed for this run.
    pub resolved: crate::ModelRef,
}

impl ModelBinding {
    /// Validates both model identities and any explicit provider identities.
    pub fn validate(&self) -> Result<(), KernelError> {
        for model in [&self.logical, &self.resolved] {
            validate_kernel_id(&model.model_id)?;
            if let Some(provider_id) = &model.provider_id {
                validate_kernel_id(provider_id)?;
            }
        }
        Ok(())
    }
}

/// Immutable capability and policy binding captured for one Run.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RunBinding {
    /// Version of this serialized contract.
    pub schema_version: u32,
    /// Authenticated principal fixed at admission.
    pub subject: SubjectRef,
    /// Digest of the bound subject identity.
    pub subject_digest: Digest,
    /// Immutable model binding for this run.
    pub model: ModelBinding,
    /// Digest of the tool catalog fixed for this run.
    pub tool_catalog_digest: Digest,
    /// Authorization policy generation fixed at admission.
    pub policy_generation: u64,
    /// Digest of the bound authorization policy.
    pub policy_digest: Digest,
    /// Digest of the bound permission boundary.
    pub permission_boundary_digest: Digest,
    /// Digest of the immutable host configuration snapshot.
    pub config_snapshot_digest: Digest,
    /// Execution budgets fixed for this run.
    pub limits: RunLimits,
}

impl RunBinding {
    /// Validates identity, digest representations, schema and run limits.
    pub fn validate(&self) -> Result<(), KernelError> {
        if self.schema_version == 0 {
            return Err(KernelError::new(
                KernelErrorCode::InvalidInput,
                "run binding schema_version must be nonzero",
            ));
        }
        validate_kernel_id(self.subject.subject_id.as_str())?;
        validate_kernel_id(&self.subject.subject_kind)?;
        for digest in [
            &self.subject_digest,
            &self.tool_catalog_digest,
            &self.policy_digest,
            &self.permission_boundary_digest,
            &self.config_snapshot_digest,
        ] {
            digest.validate()?;
        }
        self.model.validate()?;
        self.limits.validate()
    }
}

/// Validates an opaque kernel identifier without changing its value.
pub fn validate_kernel_id(value: &str) -> Result<(), KernelError> {
    if value.is_empty()
        || value.len() > 128
        || value.chars().any(|character| character.is_control())
    {
        return Err(KernelError::new(
            KernelErrorCode::InvalidInput,
            "kernel id must be 1..=128 UTF-8 bytes without control characters",
        ));
    }
    Ok(())
}

/// One DTO schema and the versions supported by one side of a contract.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SchemaSupport {
    /// Registered schema identity.
    pub schema_name: String,
    /// Supported versions of this schema.
    pub schema_versions: Vec<u32>,
}

impl SchemaSupport {
    fn validate(&self) -> Result<(), KernelError> {
        validate_kernel_id(&self.schema_name)?;
        if self.schema_versions.is_empty() {
            return Err(KernelError::new(
                KernelErrorCode::InvalidInput,
                "schema support entry must contain at least one version",
            ));
        }
        for (index, version) in self.schema_versions.iter().enumerate() {
            if *version == 0
                || self
                    .schema_versions
                    .iter()
                    .take(index)
                    .any(|previous| previous == version)
            {
                return Err(KernelError::new(
                    KernelErrorCode::InvalidInput,
                    "schema versions must be nonzero and unique",
                ));
            }
        }
        Ok(())
    }
}

/// Version capabilities published by one side of a versioned Service contract.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContractDescriptor {
    /// Version of this serialized contract.
    pub schema_version: u32,
    /// Registered service identity.
    pub service_name: String,
    /// Breaking contract generation.
    pub contract_major: u32,
    /// Lowest compatible minor contract version.
    pub min_minor: u32,
    /// Highest compatible minor contract version.
    pub max_minor: u32,
    /// Schemas supported by this participant.
    pub supported_schemas: Vec<SchemaSupport>,
}

impl ContractDescriptor {
    /// Validates the descriptor without claiming that its implementation is compliant.
    pub fn validate(&self) -> Result<(), KernelError> {
        if self.schema_version == 0 || self.contract_major == 0 {
            return Err(KernelError::new(
                KernelErrorCode::InvalidInput,
                "contract schema and major versions must be nonzero",
            ));
        }
        validate_kernel_id(&self.service_name)?;
        validate_service_major(&self.service_name, self.contract_major)?;
        if self.min_minor > self.max_minor {
            return Err(KernelError::new(
                KernelErrorCode::InvalidInput,
                "min_minor must not exceed max_minor",
            ));
        }
        for (index, schema) in self.supported_schemas.iter().enumerate() {
            schema.validate()?;
            if self
                .supported_schemas
                .iter()
                .take(index)
                .any(|previous| previous.schema_name == schema.schema_name)
            {
                return Err(KernelError::new(
                    KernelErrorCode::InvalidInput,
                    "schema names must be unique within a descriptor",
                ));
            }
        }
        Ok(())
    }

    /// Selects the highest minor and schema versions shared by both sides.
    pub fn negotiate(&self, provider: &Self) -> Result<NegotiatedContract, KernelError> {
        self.validate()?;
        provider.validate()?;
        if self.service_name != provider.service_name
            || self.contract_major != provider.contract_major
        {
            return Err(KernelError::new(
                KernelErrorCode::IncompatibleService,
                "service name and major version must match exactly",
            ));
        }
        let contract_minor = self.max_minor.min(provider.max_minor);
        if contract_minor < self.min_minor.max(provider.min_minor) {
            return Err(KernelError::new(
                KernelErrorCode::NoCompatibleMinor,
                "the service minor ranges do not overlap",
            ));
        }
        let mut selected_schemas = Vec::new();
        selected_schemas
            .try_reserve(self.supported_schemas.len())
            .map_err(|_| {
                KernelError::new(
                    KernelErrorCode::ResourceExhausted,
                    "unable to allocate the negotiated schema closure",
                )
            })?;
        for consumer_schema in &self.supported_schemas {
            let Some(provider_schema) = provider
                .supported_schemas
                .iter()
                .find(|candidate| candidate.schema_name == consumer_schema.schema_name)
            else {
                return Err(KernelError::new(
                    KernelErrorCode::NoCompatibleSchema,
                    "provider is missing a required schema",
                ));
            };
            let schema_versions = common_versions(consumer_schema, provider_schema)?;
            if schema_versions.is_empty() {
                return Err(KernelError::new(
                    KernelErrorCode::NoCompatibleSchema,
                    "the required schema versions do not overlap",
                ));
            }
            selected_schemas.push(SchemaSupport {
                schema_name: consumer_schema.schema_name.clone(),
                schema_versions,
            });
        }
        if selected_schemas.is_empty() {
            return Err(KernelError::new(
                KernelErrorCode::NoCompatibleSchema,
                "the contract has no shared DTO schema",
            ));
        }
        Ok(NegotiatedContract {
            service_name: self.service_name.clone(),
            contract_major: self.contract_major,
            contract_minor,
            selected_schemas,
        })
    }
}

/// The immutable result of selecting one compatible contract closure.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NegotiatedContract {
    /// Registered service identity.
    pub service_name: String,
    /// Breaking contract generation.
    pub contract_major: u32,
    /// Negotiated minor contract version.
    pub contract_minor: u32,
    /// Schema versions selected during negotiation.
    pub selected_schemas: Vec<SchemaSupport>,
}

/// A consumer and provider descriptor pair for one required capability.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContractBinding {
    /// Consumer compatibility requirements.
    pub consumer: ContractDescriptor,
    /// Provider compatibility declaration.
    pub provider: ContractDescriptor,
}

impl ContractBinding {
    /// Negotiates the consumer and provider closure using the same shared rules.
    pub fn negotiate(&self) -> Result<NegotiatedContract, KernelError> {
        self.consumer.negotiate(&self.provider)
    }
}

fn common_versions(
    consumer: &SchemaSupport,
    provider: &SchemaSupport,
) -> Result<Vec<u32>, KernelError> {
    let mut highest = None;
    for version in &consumer.schema_versions {
        if provider.schema_versions.contains(version)
            && highest.is_none_or(|current| *version > current)
        {
            highest = Some(*version);
        }
    }
    let mut versions = Vec::new();
    versions.try_reserve(1).map_err(|_| {
        KernelError::new(
            KernelErrorCode::ResourceExhausted,
            "unable to allocate the selected schema version",
        )
    })?;
    if let Some(version) = highest {
        versions.push(version);
    }
    Ok(versions)
}

fn validate_service_major(service_name: &str, contract_major: u32) -> Result<(), KernelError> {
    let Some((_, suffix)) = service_name.rsplit_once(".v") else {
        return Err(KernelError::new(
            KernelErrorCode::InvalidInput,
            "service name must end in a .vN major suffix",
        ));
    };
    if suffix.is_empty()
        || suffix.starts_with('0')
        || !suffix.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(KernelError::new(
            KernelErrorCode::InvalidInput,
            "service major suffix must be a canonical nonzero integer",
        ));
    }
    let suffix_major = suffix.parse::<u32>().map_err(|_| {
        KernelError::new(
            KernelErrorCode::InvalidInput,
            "service major suffix is outside the supported integer range",
        )
    })?;
    if suffix_major != contract_major {
        return Err(KernelError::new(
            KernelErrorCode::InvalidInput,
            "service major suffix must match contract_major",
        ));
    }
    Ok(())
}

mod runtime;
pub use runtime::*;
