# Fee Splitter Token Transfer

An Anchor program (v0.30.1) that wraps SPL token transfers with automatic 1% fee collection into a PDA-controlled vault. Fees are distributed via a pull-based claim pattern where each recipient independently calls `claim_fees` to withdraw their accumulated share (50/30/20).

## Architecture

```
                     +------------------+
                     |  fee_splitter    |
                     |   (program)      |
                     +--------+---------+
                              |
        +----------+----------+----------+----------+
        |          |          |          |          |
   +----v----+ +---v-----+ +-v--------+ +-v--------+
   |FeeConfig| | Vault   | | Vault    | | Vault    |
   |(data)   | | Auth    | | Token    | | State    |
   |["fee_   | | (PDA)   | | Acct(s)  | | (per     |
   | config"]| |["vault_ | |["vault", | |  mint)   |
   |         | | auth"]  | | <mint>]  | |["vault_  |
   |admin    | |         | |          | | state",  |
   |recip 1  | |signs    | |auth =   | | <mint>]  |
   |recip 2  | |CPIs for | |vault    | |          |
   |recip 3  | |vault    | |auth PDA | |total_    |
   |bump     | |xfers    | |         | |collected |
   +---------+ +---------+ |per mint | |claimed_1 |
                            +---------+ |claimed_2 |
                                        |claimed_3 |
                                        +----------+
```

### PDA Seeds

| Account | Seeds | Purpose |
|---------|-------|---------|
| FeeConfig | `["fee_config"]` | Stores admin, 3 recipients, vault authority bump (137 bytes) |
| Vault Authority | `["vault_authority"]` | Never initialized; exists only as signer for vault CPI transfers |
| Vault Token Account | `["vault", <mint>]` | Per-mint SPL token account holding collected fees, authority = vault authority PDA |
| VaultState | `["vault_state", <mint>]` | Per-mint accumulator tracking `total_collected` and per-recipient `claimed` amounts (40 bytes) |

## Instructions

### `initialize(recipient_1, recipient_2, recipient_3)`

Creates the FeeConfig PDA with three distinct, non-default recipient pubkeys. Stores the vault authority bump for later CPI signing. Admin pays for account creation. Can only be called once (PDA is unique).

### `transfer_with_fee(amount)`

1. Calculates fee: `amount * 100 / 10_000` (1%, floor division)
2. Transfers `amount - fee` from sender to recipient via `transfer_checked` CPI
3. Transfers `fee` from sender to vault via `transfer_checked` CPI
4. Increments `VaultState.total_collected += fee`

If fee rounds to 0 (amounts < 100 base units), the full amount goes to the recipient with no fee CPI or state update. Vault token account and VaultState are created via `init_if_needed` on first use per mint.

### `claim_fees()`

Pull-based withdrawal for configured recipients:

1. Caller must be one of the 3 configured recipients (signer check)
2. Calculates owed: `total_collected * share% / 100 - already_claimed`
3. Recipient 1 gets any remainder from floor division rounding
4. Transfers owed amount from vault via PDA-signed CPI
5. Updates `VaultState.claimed_X += owed`

## Fee Math

```
Transfer 10,000 tokens:
  fee = 10000 * 100 / 10000 = 100
  net = 10000 - 100 = 9900
  -> recipient gets 9900, vault gets 100

Claim from vault with total_collected = 300:
  R1: 300 * 50 / 100 = 150
  R2: 300 * 30 / 100 = 90
  R3: 300 * 20 / 100 = 60
```

### Remainder Handling

When `total_collected` isn't evenly divisible:

```
total_collected = 7:
  R1 base = floor(7 * 50 / 100) = 3
  R2      = floor(7 * 30 / 100) = 2
  R3      = floor(7 * 20 / 100) = 1
  remainder = 7 - 3 - 2 - 1 = 1
  R1 total = 3 + 1 = 4
```

## Edge Cases

| Scenario | Behavior |
|----------|----------|
| amount = 0 | Rejected: `ZeroAmount` |
| amount < 100 (fee = 0) | Full amount to recipient, no fee, no state update |
| amount = 100 (fee = 1) | Minimum amount where fee applies |
| Large amount overflow | `checked_mul`/`checked_div` protect |
| Claim with 0 owed | Rejected: `NothingToClaim` |
| Claim by non-recipient | Rejected: `UnauthorizedRecipient` |
| Duplicate recipients at init | Rejected: `DuplicateRecipients` |
| Default pubkey recipient | Rejected: `InvalidRecipient` |
| Partial claims over time | Accumulator correctly tracks incremental claims |
| Multiple mints | Separate vault + vault_state per mint, claims independent |

## Design Decisions

1. **Pull-based claims** over push distribution -- more resilient, each recipient independent, standard security pattern
2. **Accumulator pattern** -- `VaultState` tracks `total_collected` and per-recipient `claimed` amounts for correct incremental claims
3. **Config account** over hardcoded recipients -- enables testing with arbitrary wallets
4. **`init_if_needed`** for vault accounts -- auto-creates on first transfer per mint, no separate setup tx needed
5. **Single vault authority PDA** for all mints -- simpler than per-mint authorities
6. **Floor rounding** on fees -- user-friendly, no fee for micro-transfers
7. **`transfer_checked`** over `transfer` -- safer, validates decimals, Token-2022 compatible
8. **Two direct sender CPIs** -- sender transfers net + fee directly (cheaper than vault-mediated routing)
9. **PDA token accounts** (not ATAs) for vault -- allows program-derived seeds `["vault", <mint>]`
10. **Boxed accounts** in TransferWithFee -- prevents SBF stack overflow from large `try_accounts` frame

## Project Structure

```
loadout-challenge/
  Anchor.toml
  Cargo.toml
  package.json
  tsconfig.json
  programs/fee-splitter/
    Cargo.toml
    Xargo.toml
    src/
      lib.rs              # Program entrypoint, instruction dispatch
      state.rs            # FeeConfig + VaultState account definitions
      error.rs            # Custom error codes
      constants.rs        # Seeds, fee BPS, share percentages
      instructions/
        mod.rs
        initialize.rs     # FeeConfig setup
        transfer_with_fee.rs  # Wrapped transfer + fee collection
        claim_fees.rs     # Pull-based fee withdrawal
  tests/
    fee-splitter.ts       # 17 tests covering all scenarios
  migrations/
    deploy.ts
```

## Building and Testing

```bash
anchor build
yarn install
anchor test
```

## Test Coverage

- **Initialization**: valid init, double-init rejection, duplicate recipients
- **Transfer**: standard fee (10,000 -> 9,900 + 100 fee), small amount (50 -> no fee), minimum fee (100 -> 99 + 1), zero amount error, accumulation across transfers
- **Claims**: R1 claims 50%, R2 claims 30%, R3 claims 20%, nothing-owed rejection, non-recipient rejection, incremental claims after more transfers
- **Remainder**: total_collected = 7 -> R1 gets 4, R2 gets 2, R3 gets 1 (sum = 7)
- **Multi-mint**: separate vault + state per mint, independent claims
