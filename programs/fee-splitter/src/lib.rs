use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("7svkujYgE574pEri8SUnxnz6LhjHmawDcPB2dN77v1bU");

#[program]
pub mod fee_splitter {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        recipient_1: Pubkey,
        recipient_2: Pubkey,
        recipient_3: Pubkey,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, recipient_1, recipient_2, recipient_3)
    }

    pub fn transfer_with_fee(ctx: Context<TransferWithFee>, amount: u64) -> Result<()> {
        instructions::transfer_with_fee::handler(ctx, amount)
    }

    pub fn claim_fees(ctx: Context<ClaimFees>) -> Result<()> {
        instructions::claim_fees::handler(ctx)
    }
}
