#![allow(dead_code)]
//! LAPS model for Vetka M7 (implementer A).
//!
//! Pure, provider-independent model for the Local Administrator Password
//! Solution (LAPS) surface. A LAPS-enabled computer carries a password
//! descriptor (`LapsPassword`) with the current password value, its expiry
//! timestamp and an encrypted-variant flag. The encrypted-variant rights
//! refusal names the variant and the right so a privileged read/expire is
//! refused visibly, never silently dropped (AGENTS.md §7). Expiry is explicit:
//! `is_expired` compares the expiry timestamp against "now", and `expire_now`
//! flips the expiry flag. Validation is pure and refuses empty fields naming
//! the offending field.

/// The LAPS password descriptor the properties tab renders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LapsPassword {
    /// The current LAPS password value (never a secret for another principal).
    pub password: String,
    /// ISO-8601 timestamp the password expires at.
    pub expiration: String,
    /// True when the stored value is the encrypted-variant form.
    pub encrypted: bool,
}

/// Outcome of a LAPS read against a provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LapsReadOutcome {
    /// The computer carries a LAPS password; the descriptor is returned.
    Password(LapsPassword),
    /// The computer exists but has no LAPS password set (surfaced, not silent).
    NoPassword,
}

/// The rights the LAPS surface can refuse on an encrypted variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LapsRight {
    /// Reading the clear-text password of an encrypted variant.
    ReadPassword,
    /// Expiring the password of an encrypted variant now.
    ExpireNow,
}

impl LapsRight {
    /// Human-readable right name the refusal names.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::ReadPassword => "чтение пароля",
            Self::ExpireNow => "немедленное истечение срока действия",
        }
    }
}

/// Validate a LAPS descriptor before it reaches the provider.
///
/// The password must be non-empty and the expiry timestamp must be non-empty.
/// The returned refusal names the offending field so the caller can surface it
/// instead of dropping the request.
pub fn validate_laps_password(password: &LapsPassword) -> Result<(), String> {
    if password.password.trim().is_empty() {
        return Err("Пароль LAPS не задан. Чтение не выполнено.".into());
    }
    if password.expiration.trim().is_empty() {
        return Err("Срок действия пароля LAPS не задан. Чтение не выполнено.".into());
    }
    Ok(())
}

/// Decide whether `password` is expired at `now` (ISO-8601 string comparison).
///
/// The comparison is lexical on the timestamp string (the demo data stores
/// ISO-8601 UTC stamps that compare correctly); a missing expiry is treated as
/// not expired so an unmanaged computer never renders a false expiry.
pub fn is_expired(password: &LapsPassword, now: &str) -> bool {
    if password.expiration.trim().is_empty() {
        return false;
    }
    now.trim() >= password.expiration.trim()
}

/// Flip the expiry flag of `password` to "expired now".
///
/// Returns the updated descriptor. The encrypted-variant refusal is the
/// caller's responsibility (`refuse_encrypted_variant_right`); this function
/// only mutates the expiry timestamp to `now`.
pub fn expire_now(password: &LapsPassword, now: &str) -> LapsPassword {
    LapsPassword {
        password: password.password.clone(),
        expiration: now.into(),
        encrypted: password.encrypted,
    }
}

/// Refuse an encrypted-variant LAPS right, naming the variant and the right.
///
/// The refusal is never silent: the returned message names both the encrypted
/// variant and the requested right so the operator sees exactly why the read
/// or expire-now was refused (AGENTS.md §7).
pub fn refuse_encrypted_variant_right(
    password: &LapsPassword,
    right: LapsRight,
) -> Result<(), String> {
    if !password.encrypted {
        return Ok(());
    }
    Err(format!(
        "Зашифрованный вариант LAPS: {} недоступно (зашифрованный вариант). Операция отклонена.",
        right.display_name()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laps_expiry_compares_now_against_expiration() {
        let password = LapsPassword {
            password: "kL9#mP2$vR7@wQ1!".into(),
            expiration: "2026-12-01T12:00:00Z".into(),
            encrypted: false,
        };
        assert!(is_expired(&password, "2026-12-02T00:00:00Z"));
        assert!(!is_expired(&password, "2026-11-30T00:00:00Z"));
    }

    #[test]
    fn laps_missing_expiration_is_not_expired() {
        let password = LapsPassword {
            password: "kL9#mP2$vR7@wQ1!".into(),
            expiration: String::new(),
            encrypted: false,
        };
        assert!(!is_expired(&password, "2026-12-02T00:00:00Z"));
    }

    #[test]
    fn laps_expire_now_flips_the_expiry_flag_to_now() {
        let password = LapsPassword {
            password: "kL9#mP2$vR7@wQ1!".into(),
            expiration: "2026-12-01T12:00:00Z".into(),
            encrypted: false,
        };
        let expired = expire_now(&password, "2026-12-02T00:00:00Z");
        assert_eq!(expired.expiration, "2026-12-02T00:00:00Z");
        assert_eq!(expired.password, password.password);
        assert!(is_expired(&expired, "2026-12-02T00:00:00Z"));
    }

    #[test]
    fn laps_encrypted_variant_refusal_names_the_variant_and_right() {
        let password = LapsPassword {
            password: "kL9#mP2$vR7@wQ1!".into(),
            expiration: "2026-12-01T12:00:00Z".into(),
            encrypted: true,
        };
        let err = refuse_encrypted_variant_right(&password, LapsRight::ReadPassword).unwrap_err();
        assert!(
            err.contains("зашифрованный вариант"),
            "refusal must name the variant: {err}"
        );
        assert!(
            err.contains("чтение пароля"),
            "refusal must name the right: {err}"
        );

        let err = refuse_encrypted_variant_right(&password, LapsRight::ExpireNow).unwrap_err();
        assert!(
            err.contains("немедленное истечение срока действия"),
            "{err}"
        );

        // Non-encrypted variant is not refused.
        let plain = LapsPassword {
            encrypted: false,
            ..password.clone()
        };
        assert!(refuse_encrypted_variant_right(&plain, LapsRight::ReadPassword).is_ok());
    }

    #[test]
    fn laps_validate_refuses_empty_password_or_expiration_naming_the_field() {
        let err = validate_laps_password(&LapsPassword {
            password: String::new(),
            expiration: "2026-12-01T12:00:00Z".into(),
            encrypted: false,
        })
        .unwrap_err();
        assert!(err.contains("Пароль LAPS не задан"), "{err}");

        let err = validate_laps_password(&LapsPassword {
            password: "kL9#mP2$vR7@wQ1!".into(),
            expiration: String::new(),
            encrypted: false,
        })
        .unwrap_err();
        assert!(err.contains("Срок действия пароля LAPS не задан"), "{err}");
    }
}
