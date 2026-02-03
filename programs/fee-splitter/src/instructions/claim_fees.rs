use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::constants::*;
use crate::error::FeeSplitterError;
use crate::state::{FeeConfig, VaultState};

#[derive(Accounts)]
pub struct ClaimFees<'info> {
    #[account(mut)]
    pub claimer: Signer<'info>,

    #[account(
        seeds = [FEE_CONFIG_SEED],
        bump,
    )]
    pub fee_config: Account<'info, FeeConfig>,

    pub mint: InterfaceAccount<'info, Mint>,

    /// CHECK: PDA used only as token account authority, never initialized.
    #[account(
        seeds = [VAULT_AUTHORITY_SEED],
        bump = fee_config.vault_authority_bump,
    )]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = vault_authority,
        token::token_program = token_program,
        seeds = [VAULT_SEED, mint.key().as_ref()],
        bump,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [VAULT_STATE_SEED, mint.key().as_ref()],
        bump,
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = claimer,
        token::token_program = token_program,
    )]
    pub claimer_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<ClaimFees>) -> Result<()> {
    let fee_config = &ctx.accounts.fee_config;
    let vault_state = &ctx.accounts.vault_state;
    let claimer_key = ctx.accounts.claimer.key();

    // Identify which recipient the claimer is
    let (share_pct, already_claimed, recipient_index) =
        if claimer_key == fee_config.recipient_1 {
            (SHARE_1, vault_state.claimed_1, 1u8)
        } else if claimer_key == fee_config.recipient_2 {
            (SHARE_2, vault_state.claimed_2, 2u8)
        } else if claimer_key == fee_config.recipient_3 {
            (SHARE_3, vault_state.claimed_3, 3u8)
        } else {
            return err!(FeeSplitterError::UnauthorizedRecipient);
        };

    let total = vault_state.total_collected;

    // Calculate the base share via floor division
    let mut share_amount = total
        .checked_mul(share_pct)
        .ok_or(FeeSplitterError::Overflow)?
        / 100;

    // Recipient 1 gets any remainder from rounding
    if recipient_index == 1 {
        let share_2_amount = total
            .checked_mul(SHARE_2)
            .ok_or(FeeSplitterError::Overflow)?
            / 100;
        let share_3_amount = total
            .checked_mul(SHARE_3)
            .ok_or(FeeSplitterError::Overflow)?
            / 100;
        // Remainder = total - (all three floor-divided shares)
        let base_share_1 = total
            .checked_mul(SHARE_1)
            .ok_or(FeeSplitterError::Overflow)?
            / 100;
        let remainder = total
            .checked_sub(base_share_1)
            .ok_or(FeeSplitterError::Overflow)?
            .checked_sub(share_2_amount)
            .ok_or(FeeSplitterError::Overflow)?
            .checked_sub(share_3_amount)
            .ok_or(FeeSplitterError::Overflow)?;
        share_amount = share_amount
            .checked_add(remainder)
            .ok_or(FeeSplitterError::Overflow)?;
    }

    let owed = share_amount
        .checked_sub(already_claimed)
        .ok_or(FeeSplitterError::Overflow)?;

    require!(owed > 0, FeeSplitterError::NothingToClaim);

    // CPI transfer from vault to claimer, signed by vault authority PDA
    let signer_seeds: &[&[&[u8]]] = &[&[
        VAULT_AUTHORITY_SEED,
        &[fee_config.vault_authority_bump],
    ]];

    let decimals = ctx.accounts.mint.decimals;

    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.vault_token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.claimer_token_account.to_account_info(),
                authority: ctx.accounts.vault_authority.to_account_info(),
            },
            signer_seeds,
        ),
        owed,
        decimals,
    )?;

    // Update claimed amount
    let vault_state = &mut ctx.accounts.vault_state;
    match recipient_index {
        1 => {
            vault_state.claimed_1 = vault_state
                .claimed_1
                .checked_add(owed)
                .ok_or(FeeSplitterError::Overflow)?;
        }
        2 => {
            vault_state.claimed_2 = vault_state
                .claimed_2
                .checked_add(owed)
                .ok_or(FeeSplitterError::Overflow)?;
        }
        3 => {
            vault_state.claimed_3 = vault_state
                .claimed_3
                .checked_add(owed)
                .ok_or(FeeSplitterError::Overflow)?;
        }
        _ => unreachable!(),
    }

    Ok(())
}
