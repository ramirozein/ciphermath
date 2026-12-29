use crate::{MIN_PASSPHRASE_LENGTH, ToolError, operations::trim_text};
pub(super) fn validate_passphrase(passphrase: &str) -> Result<(), ToolError> {
    if trim_text(passphrase).is_empty() {
        return Err(ToolError::invalid(
            "FILE_PASSPHRASE_REQUIRED",
            "Enter a passphrase.",
        ));
    }
    Ok(())
}

pub(super) fn validate_new_passphrase(
    passphrase: &str,
    confirmation: &str,
) -> Result<(), ToolError> {
    validate_passphrase(passphrase)?;
    if passphrase.chars().count() < MIN_PASSPHRASE_LENGTH {
        return Err(ToolError::invalid(
            "FILE_PASSPHRASE_TOO_SHORT",
            "Use a passphrase with at least 15 characters.",
        ));
    }
    if passphrase != confirmation {
        return Err(ToolError::invalid(
            "FILE_PASSPHRASE_MISMATCH",
            "The passphrases do not match.",
        ));
    }
    Ok(())
}
