use anchor_lang::prelude::*;

#[account]
pub struct FeeConfig {
    pub admin: Pubkey,
    pub recipient_1: Pubkey,
    pub recipient_2: Pubkey,
    pub recipient_3: Pubkey,
    pub vault_authority_bump: u8,
}

impl FeeConfig {
    // 8 discriminator + 32*4 pubkeys + 1 bump = 137
    pub const LEN: usize = 8 + 32 * 4 + 1;
}

#[account]
pub struct VaultState {
    pub total_collected: u64,
    pub claimed_1: u64,
    pub claimed_2: u64,
    pub claimed_3: u64,
}

impl VaultState {
    // 8 discriminator + 8*4 = 40
    pub const LEN: usize = 8 + 8 * 4;
}
