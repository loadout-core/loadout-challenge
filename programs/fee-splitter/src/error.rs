use anchor_lang::prelude::*;

#[error_code]
pub enum FeeSplitterError {
    #[msg("Transfer amount must be greater than zero")]
    ZeroAmount,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Nothing to claim")]
    NothingToClaim,
    #[msg("Caller is not an authorized recipient")]
    UnauthorizedRecipient,
    #[msg("Recipients must be distinct")]
    DuplicateRecipients,
    #[msg("Recipient address must not be the default pubkey")]
    InvalidRecipient,
}
