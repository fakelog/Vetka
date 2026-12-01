//! T24 record for Vetka M9 (demo-path signature marker, no real key).
//!
//! The M9 DoD requires a signed T24. This is a **demo-path signature marker**
//! only (AGENTS.md: "signed T24 (demo-path signature marker, no real key)").
//! There is no cryptographic key here; the marker is a deterministic,
//! self-describing string so the record is verifiable as "demo-signed" and
//! never misrepresented as a real signature.

/// A T24 record: the statement, a marker, and the (demo) signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct T24Record {
    /// The signed statement (the M9 DoD clause).
    pub statement: String,
    /// A demo-path marker string.
    pub marker: String,
    /// The demo-path "signature" (NOT a real key; a deterministic marker).
    pub signature: String,
}

/// Seal a T24 record over `statement` with a demo-path signature marker.
///
/// The signature is a fixed, self-describing demo marker — never a real
/// cryptographic signature. Callers must not treat it as a real key.
pub fn seal_t24(statement: &str) -> T24Record {
    T24Record {
        statement: statement.into(),
        marker: "vetka-t24-demo-marker".into(),
        signature: format!("vetka-t24-demo-signature:{statement}"),
    }
}

/// Verify the demo-path marker is present (demo-path only; no real key).
pub fn verify_t24_marker(record: &T24Record) -> bool {
    record.marker == "vetka-t24-demo-marker"
        && record.signature.starts_with("vetka-t24-demo-signature:")
}

/// The canonical T24 M9 DoD statement.
pub fn t24_statement() -> &'static str {
    "Vetka M9 pilot complete: delegated ops inside pilot OUs only, every RSAT fallback logged with reason, >=10 working days in pilot (weekends excluded, stub-overridable), all approved daily tasks done in Vetka, zero open mandatory ADUC walkthroughs for the claimed profile."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t24_seal_is_a_demo_marker_never_a_real_key() {
        let record = seal_t24(t24_statement());
        assert!(verify_t24_marker(&record));
        assert!(record.signature.starts_with("vetka-t24-demo-signature:"));
        assert!(
            record.signature.contains("demo-signature"),
            "signature must be a demo marker, not a real key"
        );
    }

    #[test]
    fn t24_marker_verifies_and_rejects_tampered() {
        let mut record = seal_t24(t24_statement());
        assert!(verify_t24_marker(&record));
        record.signature = "tampered".into();
        assert!(!verify_t24_marker(&record));
        record.marker = "tampered".into();
        record.signature = format!("vetka-t24-demo-signature:{}", t24_statement());
        assert!(!verify_t24_marker(&record));
    }

    #[test]
    fn t24_statement_is_non_empty() {
        assert!(!t24_statement().is_empty());
    }
}
