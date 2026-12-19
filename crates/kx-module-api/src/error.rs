//! Errors a module meets: services, settings, its own start and its own settings writes.

use crate::{Capability, ModuleId, ServiceId};
use thiserror::Error;

/// Why a service could not be got or provided.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum ServiceError {
    /// The manifest does not list the service in `requires`.
    #[error("service {0} is not in the manifest's requires")]
    NotRequired(ServiceId),
    /// The service needs a capability the policy did not grant.
    #[error("service {0} needs the {cap} capability, which is not granted", cap = .1.name())]
    NotGranted(ServiceId, Capability),
    /// No running module provides the service.
    #[error("service {0} has no provider")]
    Missing(ServiceId),
    /// The manifest does not list the service in `provides`.
    #[error("service {0} is not in the manifest's provides")]
    NotDeclared(ServiceId),
    /// Another module already provides the service.
    #[error("service {0} already has a provider")]
    AlreadyProvided(ServiceId),
    /// The stored service is not the type its key names.
    #[error("service {0} is stored with another type")]
    WrongType(ServiceId),
    /// The request names another capability than the one stored with the service.
    #[error("service {0} was requested with another capability than its provider's")]
    CapabilityMismatch(ServiceId),
}

/// Why a module could not use an event.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum EventError {
    /// The event needs a capability the module was not granted.
    #[error("event {0} needs the {cap} capability, which is not granted", cap = .1.name())]
    NotGranted(&'static str, Capability),
}

/// Why a settings section could not be read, upgraded or accepted.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SettingsError {
    /// The section does not fit the settings type.
    #[error("settings do not parse: {0}")]
    Parse(String),
    /// The section parses but breaks one of the module's rules.
    #[error("settings are invalid: {0}")]
    Invalid(String),
    /// The migration from version `from` failed.
    #[error("settings migration from version {from} failed: {message}")]
    Migration {
        /// The version the failed migration started from.
        from: u32,
        /// What went wrong.
        message: String,
    },
}

/// The log name of a `SettingsError::Parse`.
const PARSE_KIND: &str = "settings do not parse";
/// The log name of a `SettingsError::Invalid`.
const INVALID_KIND: &str = "settings break a rule";
/// The log name of a `SettingsError::Migration`.
const MIGRATION_KIND: &str = "settings migration failed";

impl SettingsError {
    /// A short fixed name of the error's kind, safe to log; the error's own text may quote a file value.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Parse(_) => PARSE_KIND,
            Self::Invalid(_) => INVALID_KIND,
            Self::Migration { .. } => MIGRATION_KIND,
        }
    }
}

/// Why a module failed to start; the kernel marks it `Failed` and keeps the rest running.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ModuleError {
    /// A service could not be got or provided.
    #[error(transparent)]
    Service(#[from] ServiceError),
    /// An event needs a capability the module lacks.
    #[error(transparent)]
    Event(#[from] EventError),
    /// The module's settings were unusable.
    #[error(transparent)]
    Settings(#[from] SettingsError),
    /// The OS did not unlock the module's saved data; a later try may work.
    #[error("its saved data is locked")]
    Locked,
    /// The module's own start failed; the reason is a short fixed text and never holds user data.
    #[error("start failed: {0}")]
    Start(&'static str),
}

/// Why a module's own settings write failed; log it by `kind`, since an `Invalid` text may quote a settings value.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum WriteError {
    /// The module's validator refused the key or the value; nothing changed.
    #[error(transparent)]
    Invalid(#[from] SettingsError),
    /// The section cannot change: no settings, a newer version, the version key, or a panic.
    #[error("the settings of module {0} cannot change")]
    Refused(ModuleId),
    /// The value holds for this run, but the settings file could not be saved.
    #[error("the settings were not saved")]
    Unsaved,
}

/// The log name of a `WriteError::Refused`.
const REFUSED_KIND: &str = "settings cannot change";
/// The log name of a `WriteError::Unsaved`.
const UNSAVED_KIND: &str = "settings not saved";

impl WriteError {
    /// A short fixed name of the error's kind, safe to log: an `Invalid` write gives its `SettingsError::kind`.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Invalid(e) => e.kind(),
            Self::Refused(_) => REFUSED_KIND,
            Self::Unsaved => UNSAVED_KIND,
        }
    }

    /// True when the values still hold for this run: the store took them, and only the file was not saved.
    #[must_use]
    pub fn holds(&self) -> bool {
        matches!(self, Self::Unsaved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIC: ServiceId = ServiceId::new("mic");

    fn fail_service() -> Result<(), ModuleError> {
        Err(ServiceError::Missing(MIC))?
    }

    fn fail_settings() -> Result<(), ModuleError> {
        Err(SettingsError::Parse("bad".into()))?
    }

    #[test]
    fn question_mark_wraps_service_and_settings_errors() {
        assert_eq!(
            fail_service(),
            Err(ModuleError::Service(ServiceError::Missing(MIC)))
        );
        let parse = SettingsError::Parse("bad".into());
        assert_eq!(fail_settings(), Err(ModuleError::Settings(parse)));
    }

    #[test]
    fn a_settings_kind_is_fixed_and_never_quotes_the_value() {
        let value = "hunter2";
        let migration = SettingsError::Migration {
            from: 1,
            message: value.into(),
        };
        let all = [
            SettingsError::Parse(value.into()),
            SettingsError::Invalid(value.into()),
            migration,
        ];
        let kinds: Vec<&str> = all.iter().map(SettingsError::kind).collect();
        assert!(kinds.iter().all(|k| !k.is_empty() && !k.contains(value)));
        assert!(kinds[0] != kinds[1] && kinds[1] != kinds[2] && kinds[0] != kinds[2]);
    }

    #[test]
    fn a_write_error_is_logged_by_a_fixed_kind() {
        let value = "hunter2";
        let invalid = SettingsError::Invalid(value.into());
        let all = [
            WriteError::Invalid(invalid.clone()),
            WriteError::Refused(ModuleId::new("a")),
            WriteError::Unsaved,
        ];
        let kinds: Vec<&str> = all.iter().map(WriteError::kind).collect();
        assert_eq!(kinds[0], invalid.kind());
        assert!(kinds.iter().all(|k| !k.is_empty() && !k.contains(value)));
        assert!(kinds[0] != kinds[1] && kinds[1] != kinds[2] && kinds[0] != kinds[2]);
    }

    #[test]
    fn only_an_unsaved_write_still_holds() {
        let refused = WriteError::Refused(ModuleId::new("a"));
        let invalid = WriteError::Invalid(SettingsError::Invalid("bad".into()));
        assert!(WriteError::Unsaved.holds());
        assert!(!refused.holds() && !invalid.holds());
    }

    #[test]
    fn not_granted_names_the_capability() {
        let err = ServiceError::NotGranted(MIC, Capability::Microphone);
        let text = err.to_string();
        assert!(
            text.contains("mic") && text.contains(Capability::Microphone.name()),
            "{text}"
        );
    }
}
