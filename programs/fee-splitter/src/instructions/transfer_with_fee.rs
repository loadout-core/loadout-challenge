use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::constants::*;
use crate::error::FeeSplitterError;
use crate::state::{FeeConfig, VaultState};

#[derive(Accounts)]
pub struct TransferWithFee<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(
        seeds = [FEE_CONFIG_SEED],
        bump,
    )]
    pub fee_config: Box<Account<'info, FeeConfig>>,

    pub mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = sender,
    )]
    pub sender_token_account: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        mut,
        token::mint = mint,
    )]
    pub recipient_token_account: Box<InterfaceAccount<'info, TokenAccount>>,

    /// CHECK: PDA used only as token account authority for vault CPIs, never initialized.
    #[account(
        seeds = [VAULT_AUTHORITY_SEED],
        bump = fee_config.vault_authority_bump,
    )]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        init_if_needed,
        payer = sender,
        token::mint = mint,
        token::authority = vault_authority,
        token::token_program = token_program,
        seeds = [VAULT_SEED, mint.key().as_ref()],
        bump,
    )]
    pub vault_token_account: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = sender,
        space = VaultState::LEN,
        seeds = [VAULT_STATE_SEED, mint.key().as_ref()],
        bump,
    )]
    pub vault_state: Box<Account<'info, VaultState>>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<TransferWithFee>, amount: u64) -> Result<()> {
    require!(amount > 0, FeeSplitterError::ZeroAmount);

    let fee = amount
        .checked_mul(FEE_BASIS_POINTS)
        .ok_or(FeeSplitterError::Overflow)?
        / BASIS_POINTS_DIVISOR;

    let net_amount = amount
        .checked_sub(fee)
        .ok_or(FeeSplitterError::Overflow)?;

    let decimals = ctx.accounts.mint.decimals;

    // Transfer net amount from sender to recipient
    token_interface::transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.sender_token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.recipient_token_account.to_account_info(),
                authority: ctx.accounts.sender.to_account_info(),
            },
        ),
        net_amount,
        decimals,
    )?;

    // Transfer fee from sender to vault (skip if fee rounds to 0)
    if fee > 0 {
        token_interface::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.sender_token_account.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.vault_token_account.to_account_info(),
                    authority: ctx.accounts.sender.to_account_info(),
                },
            ),
            fee,
            decimals,
        )?;

        let vault_state = &mut ctx.accounts.vault_state;
        vault_state.total_collected = vault_state
            .total_collected
            .checked_add(fee)
            .ok_or(FeeSplitterError::Overflow)?;
    }

    Ok(())
}
