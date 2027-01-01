// SPDX-License-Identifier: MIT
use floom_platform::{
    CertificationError, CertificationLookup, CertificationRecord, CertificationState,
    CertificationStatus, DeclaredSupport, ImplementationEvidence, ReviewRecord,
    query_certification,
};

fn review(reason: &str) -> ReviewRecord {
    ReviewRecord {
        reviewed_on: "2027-01-01".into(),
        reviewer: "owner".into(),
        reason: reason.into(),
        evidence_reference: "commit:abc, command:inventory, result:observed".into(),
        platform_version: "platform-version".into(),
    }
}

fn state(
    implementation: ImplementationEvidence,
    certification: CertificationStatus,
) -> CertificationState {
    CertificationState {
        implementation,
        certification,
    }
}

fn record_with(state_value: CertificationState) -> CertificationRecord {
    record_for("desktop", "WINDOWING", "desktop-backend", state_value)
}

fn record_for(
    platform: &str,
    capability: &str,
    provider: &str,
    state_value: CertificationState,
) -> CertificationRecord {
    CertificationRecord::new(
        platform,
        capability,
        provider,
        state_value,
        review("initial"),
    )
    .unwrap()
}

#[test]
fn initial_record_keeps_both_dimensions_and_its_review() {
    let record = record_with(state(
        ImplementationEvidence::NotAudited,
        CertificationStatus::Pending,
    ));

    assert_eq!(record.platform(), "desktop");
    assert_eq!(record.capability(), "WINDOWING");
    assert_eq!(record.provider(), "desktop-backend");
    assert_eq!(
        record.state(),
        state(
            ImplementationEvidence::NotAudited,
            CertificationStatus::Pending
        )
    );
    assert_eq!(record.history().len(), 1);
    assert_eq!(record.history()[0].before, None);
    assert_eq!(record.history()[0].after, record.state());
    assert_eq!(record.history()[0].review.reason, "initial");
    assert_eq!(record.declared_support(), DeclaredSupport::Unsupported);
}

#[test]
fn only_supported_certification_is_declared_supported() {
    let supported = record_with(state(
        ImplementationEvidence::Present,
        CertificationStatus::Supported,
    ));
    assert_eq!(supported.declared_support(), DeclaredSupport::Supported);

    for certification in [
        CertificationStatus::Pending,
        CertificationStatus::Unsupported,
        CertificationStatus::NeedsRecheck,
    ] {
        let record = record_with(state(ImplementationEvidence::Present, certification));
        assert_eq!(
            record.declared_support(),
            DeclaredSupport::Unsupported,
            "{certification:?} must not be declared supported"
        );
    }
}

#[test]
fn missing_or_stub_evidence_cannot_be_supported() {
    for implementation in [
        ImplementationEvidence::Unknown,
        ImplementationEvidence::NotAudited,
        ImplementationEvidence::Stub,
        ImplementationEvidence::Absent,
    ] {
        let result = CertificationRecord::new(
            "desktop",
            "WINDOWING",
            "desktop-backend",
            state(implementation, CertificationStatus::Supported),
            review("bad support"),
        );
        assert!(
            matches!(
                result,
                Err(CertificationError::InvalidState {
                    implementation: rejected,
                    certification: CertificationStatus::Supported,
                }) if rejected == implementation
            ),
            "{implementation:?} unexpectedly allowed Supported"
        );
    }
}

#[test]
fn reviewed_transition_keeps_history_and_can_recertify() {
    let mut record = record_with(state(
        ImplementationEvidence::Unknown,
        CertificationStatus::Pending,
    ));

    record
        .transition(
            state(
                ImplementationEvidence::Present,
                CertificationStatus::NeedsRecheck,
            ),
            review("provider found; old evidence needs recheck"),
        )
        .unwrap();
    record
        .transition(
            state(
                ImplementationEvidence::Present,
                CertificationStatus::Unsupported,
            ),
            review("platform behavior not accepted"),
        )
        .unwrap();
    record
        .transition(
            state(
                ImplementationEvidence::Present,
                CertificationStatus::Supported,
            ),
            review("platform acceptance evidence"),
        )
        .unwrap();

    assert_eq!(
        record.state(),
        state(
            ImplementationEvidence::Present,
            CertificationStatus::Supported
        )
    );
    assert_eq!(record.declared_support(), DeclaredSupport::Supported);
    assert_eq!(record.history().len(), 4);
    assert_eq!(
        record.history()[1].before,
        Some(state(
            ImplementationEvidence::Unknown,
            CertificationStatus::Pending
        ))
    );
    assert_eq!(
        record.history()[2].before,
        Some(state(
            ImplementationEvidence::Present,
            CertificationStatus::NeedsRecheck
        ))
    );
    assert_eq!(
        record.history()[3].review.reason,
        "platform acceptance evidence"
    );
}

#[test]
fn invalid_review_is_rejected_without_changing_state() {
    let mut record = record_with(state(
        ImplementationEvidence::Present,
        CertificationStatus::Pending,
    ));
    let before = record.clone();
    let mut invalid = review("missing reviewer");
    invalid.reviewer = "  ".into();

    let error = record
        .transition(
            state(
                ImplementationEvidence::Present,
                CertificationStatus::Supported,
            ),
            invalid,
        )
        .unwrap_err();

    assert_eq!(error, CertificationError::EmptyField("reviewer"));
    assert_eq!(record, before);
}

#[test]
fn unchanged_state_is_not_a_transition() {
    let mut record = record_with(state(
        ImplementationEvidence::Present,
        CertificationStatus::Pending,
    ));
    let before = record.clone();

    let error = record
        .transition(record.state(), review("same state"))
        .unwrap_err();

    assert_eq!(error, CertificationError::StateUnchanged);
    assert_eq!(record, before);
}

#[test]
fn query_matches_all_three_identity_fields() {
    let records = [
        record_for(
            "desktop",
            "WINDOWING",
            "desktop-backend",
            state(
                ImplementationEvidence::Present,
                CertificationStatus::Supported,
            ),
        ),
        record_for(
            "web",
            "CLIPBOARD",
            "web-backend",
            state(
                ImplementationEvidence::Present,
                CertificationStatus::Pending,
            ),
        ),
    ];

    let desktop = query_certification(&records, "desktop", "WINDOWING", "desktop-backend");
    assert!(matches!(desktop, CertificationLookup::Found(_)));
    assert_eq!(
        desktop.certification_status(),
        Some(CertificationStatus::Supported)
    );
    assert_eq!(
        desktop.implementation_evidence(),
        Some(ImplementationEvidence::Present)
    );
    assert_eq!(desktop.declared_support(), DeclaredSupport::Supported);
    assert_eq!(
        desktop.record().map(|r| r.provider()),
        Some("desktop-backend")
    );

    let web = query_certification(&records, "web", "CLIPBOARD", "web-backend");
    assert_eq!(
        web.certification_status(),
        Some(CertificationStatus::Pending)
    );
    assert_eq!(
        web.implementation_evidence(),
        Some(ImplementationEvidence::Present)
    );
    assert_eq!(web.declared_support(), DeclaredSupport::Unsupported);
}

#[test]
fn query_missing_or_mismatched_identity_is_not_supported() {
    let records = [record_for(
        "desktop",
        "WINDOWING",
        "desktop-backend",
        state(
            ImplementationEvidence::Present,
            CertificationStatus::Supported,
        ),
    )];

    for lookup in [
        query_certification(&records, "web", "WINDOWING", "desktop-backend"),
        query_certification(&records, "desktop", "TOUCH", "desktop-backend"),
        query_certification(&records, "desktop", "WINDOWING", "other-provider"),
        query_certification(&[], "desktop", "WINDOWING", "desktop-backend"),
    ] {
        assert_eq!(lookup, CertificationLookup::Missing);
        assert_eq!(lookup.record(), None);
        assert_eq!(lookup.state(), None);
        assert_eq!(lookup.certification_status(), None);
        assert_eq!(lookup.implementation_evidence(), None);
        assert_eq!(lookup.declared_support(), DeclaredSupport::Unsupported);
    }
}

#[test]
fn pending_needs_recheck_and_unsupported_never_project_to_supported() {
    for status in [
        CertificationStatus::Pending,
        CertificationStatus::NeedsRecheck,
        CertificationStatus::Unsupported,
    ] {
        let records = [record_for(
            "desktop",
            "WINDOWING",
            "desktop-backend",
            state(ImplementationEvidence::Present, status),
        )];
        let lookup = query_certification(&records, "desktop", "WINDOWING", "desktop-backend");

        assert_eq!(lookup.certification_status(), Some(status));
        assert_eq!(
            lookup.implementation_evidence(),
            Some(ImplementationEvidence::Present)
        );
        assert_eq!(lookup.declared_support(), DeclaredSupport::Unsupported);
    }
}

#[test]
fn conflicting_duplicate_identity_is_never_supported() {
    let records = [
        record_for(
            "desktop",
            "WINDOWING",
            "desktop-backend",
            state(
                ImplementationEvidence::Present,
                CertificationStatus::Supported,
            ),
        ),
        record_for(
            "desktop",
            "WINDOWING",
            "desktop-backend",
            state(
                ImplementationEvidence::Present,
                CertificationStatus::Pending,
            ),
        ),
    ];

    let lookup = query_certification(&records, "desktop", "WINDOWING", "desktop-backend");
    assert_eq!(lookup, CertificationLookup::Conflict);
    assert_eq!(lookup.record(), None);
    assert_eq!(lookup.state(), None);
    assert_eq!(lookup.certification_status(), None);
    assert_eq!(lookup.implementation_evidence(), None);
    assert_eq!(lookup.declared_support(), DeclaredSupport::Unsupported);
}

#[test]
fn incomplete_records_are_rejected_before_query() {
    let result = CertificationRecord::new(
        "",
        "WINDOWING",
        "desktop-backend",
        state(
            ImplementationEvidence::Present,
            CertificationStatus::Supported,
        ),
        review("missing platform"),
    );
    assert!(matches!(
        result,
        Err(CertificationError::EmptyField("platform"))
    ));

    let records = [record_for(
        "desktop",
        "WINDOWING",
        "desktop-backend",
        state(
            ImplementationEvidence::Present,
            CertificationStatus::Supported,
        ),
    )];
    let lookup = query_certification(&records, "", "WINDOWING", "desktop-backend");
    assert_eq!(lookup, CertificationLookup::Missing);
    assert_eq!(lookup.declared_support(), DeclaredSupport::Unsupported);
}
