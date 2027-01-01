// SPDX-License-Identifier: MIT
//! Executable ADR-06 records for platform capability certification.
//!
//! The model keeps implementation evidence and certification status separate,
//! requires a review record for every state (including the first), and maps
//! every non-supported certification to an external `Unsupported` declaration.
//! It does not choose an authoritative matrix source, storage format, platform
//! list, validation levels, or any platform capability conclusion.

use std::fmt;

/// What implementation evidence has actually been observed (ADR-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImplementationEvidence {
    Unknown,
    NotAudited,
    Present,
    Partial,
    Stub,
    Absent,
}

/// The review conclusion for a capability, independent of implementation evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CertificationStatus {
    Pending,
    Supported,
    Unsupported,
    NeedsRecheck,
}

/// What may be declared outside the record (AC-6 / ADR-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeclaredSupport {
    Supported,
    Unsupported,
}

/// The two independent dimensions of one certification record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CertificationState {
    pub implementation: ImplementationEvidence,
    pub certification: CertificationStatus,
}

/// The minimum review metadata required for an initial record or transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewRecord {
    pub reviewed_on: String,
    pub reviewer: String,
    pub reason: String,
    pub evidence_reference: String,
    pub platform_version: String,
}

/// An audited state transition, including the initial record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionRecord {
    pub before: Option<CertificationState>,
    pub after: CertificationState,
    pub review: ReviewRecord,
}

/// A Platform × Capability × Provider record with its transition history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificationRecord {
    platform: String,
    capability: String,
    provider: String,
    state: CertificationState,
    history: Vec<TransitionRecord>,
}

/// Result of a read-only certification lookup over caller-owned records.
///
/// `Missing` is not `Absent`: it says no record was supplied for the exact
/// tuple, while `DeclaredSupport::Unsupported` is the AC-6 external projection
/// required for an unverified absence of evidence. More than one matching
/// record is ambiguous (`Conflict`) and is never optimistically declared.
/// Incomplete records cannot enter this query because `CertificationRecord`
/// validates its required fields and state at construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertificationLookup<'a> {
    Missing,
    Found(&'a CertificationRecord),
    Conflict,
}

impl<'a> CertificationLookup<'a> {
    pub fn record(self) -> Option<&'a CertificationRecord> {
        match self {
            Self::Found(record) => Some(record),
            Self::Missing | Self::Conflict => None,
        }
    }

    pub fn implementation_evidence(self) -> Option<ImplementationEvidence> {
        self.record().map(|record| record.state().implementation)
    }

    pub fn certification_status(self) -> Option<CertificationStatus> {
        self.record().map(|record| record.state().certification)
    }

    pub fn state(self) -> Option<CertificationState> {
        self.record().map(CertificationRecord::state)
    }

    /// Project the queried record to the external declaration required by
    /// AC-6. Missing and conflicting records are never declared supported.
    pub fn declared_support(self) -> DeclaredSupport {
        match self {
            Self::Found(record) => record.declared_support(),
            Self::Missing | Self::Conflict => DeclaredSupport::Unsupported,
        }
    }
}

/// Find one certification record by exact Platform x Capability x Provider.
///
/// The caller supplies the record set; there is no global registry or implicit
/// storage. Matching is exact and case-sensitive.
pub fn query_certification<'a>(
    records: &'a [CertificationRecord],
    platform: &str,
    capability: &str,
    provider: &str,
) -> CertificationLookup<'a> {
    let mut matches = records.iter().filter(|record| {
        record.platform() == platform
            && record.capability() == capability
            && record.provider() == provider
    });
    match (matches.next(), matches.next()) {
        (None, _) => CertificationLookup::Missing,
        (Some(record), None) => CertificationLookup::Found(record),
        (Some(_), Some(_)) => CertificationLookup::Conflict,
    }
}

/// Why a record or transition was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CertificationError {
    EmptyField(&'static str),
    InvalidState {
        implementation: ImplementationEvidence,
        certification: CertificationStatus,
    },
    StateUnchanged,
}

impl fmt::Display for CertificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField(field) => write!(f, "missing required field: {field}"),
            Self::InvalidState {
                implementation,
                certification,
            } => write!(
                f,
                "certification {certification:?} cannot be paired with implementation evidence {implementation:?}"
            ),
            Self::StateUnchanged => f.write_str("transition does not change state"),
        }
    }
}

impl std::error::Error for CertificationError {}

impl CertificationRecord {
    /// Create a record and its mandatory initial review.
    ///
    /// ```
    /// use floom_platform::{
    ///     CertificationRecord, CertificationState, CertificationStatus,
    ///     DeclaredSupport, ImplementationEvidence, ReviewRecord,
    /// };
    ///
    /// let mut record = CertificationRecord::new(
    ///     "desktop",
    ///     "WINDOWING",
    ///     "desktop-backend",
    ///     CertificationState {
    ///         implementation: ImplementationEvidence::Unknown,
    ///         certification: CertificationStatus::Pending,
    ///     },
    ///     ReviewRecord {
    ///         reviewed_on: "2027-01-01".into(),
    ///         reviewer: "owner".into(),
    ///         reason: "initial inventory".into(),
    ///         evidence_reference: "commit:abc, command:inventory".into(),
    ///         platform_version: "macOS 15".into(),
    ///     },
    /// )
    /// .unwrap();
    ///
    /// assert_eq!(record.declared_support(), DeclaredSupport::Unsupported);
    /// ```
    pub fn new(
        platform: impl Into<String>,
        capability: impl Into<String>,
        provider: impl Into<String>,
        state: CertificationState,
        review: ReviewRecord,
    ) -> Result<Self, CertificationError> {
        let platform = platform.into();
        let capability = capability.into();
        let provider = provider.into();
        ensure_non_empty("platform", &platform)?;
        ensure_non_empty("capability", &capability)?;
        ensure_non_empty("provider", &provider)?;
        validate_state(state)?;
        validate_review(&review)?;

        let record = Self {
            platform,
            capability,
            provider,
            state,
            history: vec![TransitionRecord {
                before: None,
                after: state,
                review,
            }],
        };
        Ok(record)
    }

    pub fn platform(&self) -> &str {
        &self.platform
    }

    pub fn capability(&self) -> &str {
        &self.capability
    }

    pub fn provider(&self) -> &str {
        &self.provider
    }

    pub fn state(&self) -> CertificationState {
        self.state
    }

    pub fn history(&self) -> &[TransitionRecord] {
        &self.history
    }

    /// Only a `Supported` certification may be declared as supported externally.
    pub fn declared_support(&self) -> DeclaredSupport {
        match self.state.certification {
            CertificationStatus::Supported => DeclaredSupport::Supported,
            CertificationStatus::Pending
            | CertificationStatus::Unsupported
            | CertificationStatus::NeedsRecheck => DeclaredSupport::Unsupported,
        }
    }

    /// Apply a reviewed state change, preserving the prior history.
    pub fn transition(
        &mut self,
        next: CertificationState,
        review: ReviewRecord,
    ) -> Result<(), CertificationError> {
        validate_state(next)?;
        validate_review(&review)?;
        if next == self.state {
            return Err(CertificationError::StateUnchanged);
        }

        self.history.push(TransitionRecord {
            before: Some(self.state),
            after: next,
            review,
        });
        self.state = next;
        Ok(())
    }
}

fn ensure_non_empty(field: &'static str, value: &str) -> Result<(), CertificationError> {
    if value.trim().is_empty() {
        Err(CertificationError::EmptyField(field))
    } else {
        Ok(())
    }
}

fn validate_review(review: &ReviewRecord) -> Result<(), CertificationError> {
    ensure_non_empty("reviewed_on", &review.reviewed_on)?;
    ensure_non_empty("reviewer", &review.reviewer)?;
    ensure_non_empty("reason", &review.reason)?;
    ensure_non_empty("evidence_reference", &review.evidence_reference)?;
    ensure_non_empty("platform_version", &review.platform_version)
}

fn validate_state(state: CertificationState) -> Result<(), CertificationError> {
    let cannot_support = matches!(
        state.implementation,
        ImplementationEvidence::Unknown
            | ImplementationEvidence::NotAudited
            | ImplementationEvidence::Stub
            | ImplementationEvidence::Absent
    );
    if state.certification == CertificationStatus::Supported && cannot_support {
        Err(CertificationError::InvalidState {
            implementation: state.implementation,
            certification: state.certification,
        })
    } else {
        Ok(())
    }
}
