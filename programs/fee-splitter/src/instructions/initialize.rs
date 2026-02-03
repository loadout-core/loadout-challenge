use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::FeeSplitterError;
use crate::state::FeeConfig;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = FeeConfig::LEN,
        seeds = [FEE_CONFIG_SEED],
        bump,
    )]
    pub fee_config: Account<'info, FeeConfig>,

    /// CHECK: This PDA is never initialized; it only exists as a signer for vault CPIs.
    #[account(
        seeds = [VAULT_AUTHORITY_SEED],
        bump,
    )]
    pub vault_authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialize>,
    recipient_1: Pubkey,
    recipient_2: Pubkey,
    recipient_3: Pubkey,
) -> Result<()> {
    require!(
        recipient_1 != Pubkey::default()
            && recipient_2 != Pubkey::default()
            && recipient_3 != Pubkey::default(),
        FeeSplitterError::InvalidRecipient
    );

    require!(
        recipient_1 != recipient_2
            && recipient_1 != recipient_3
            && recipient_2 != recipient_3,
        FeeSplitterError::DuplicateRecipients
    );

    let fee_config = &mut ctx.accounts.fee_config;
    fee_config.admin = ctx.accounts.admin.key();
    fee_config.recipient_1 = recipient_1;
    fee_config.recipient_2 = recipient_2;
    fee_config.recipient_3 = recipient_3;
    fee_config.vault_authority_bump = ctx.bumps.vault_authority;

    Ok(())
}
