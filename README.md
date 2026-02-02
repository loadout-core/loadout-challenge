# Fee Splitter Token Transfer Challenge

## Overview

Build an Anchor program that wraps standard SPL token transfers with an automatic fee mechanism. When users transfer tokens through your program, **1% of the transfer amount** is collected into a **program-controlled vault**. Accumulated fees can later be distributed across **three predefined recipient addresses** using a separate instruction.

---

## Requirements

| # | Requirement | Details |
|---|-------------|---------|
| 1 | Wrapped transfers | Transfers must be routed through your program (not direct SPL token transfers). |
| 2 | Fee collection | Deduct **1%** from each transfer amount and collect it into a vault. |
| 3 | Program-controlled vault | The vault must be an SPL token account controlled by a **program-derived PDA authority**. |
| 4 | Mint-agnostic design | The program must work with **any SPL token mint**. |
| 5 | Fee distribution | Provide a mechanism to distribute accumulated vault funds to **three recipient addresses** using a **50% / 30% / 20%** split. |
| 6 | Recipient configuration | Recipient addresses may be hardcoded or configured at initialization, but must be deterministic and validated. |
| 7 | Safety & validation | Properly validate token accounts, mints, authorities, and signer requirements. |
| 8 | Edge cases | Define and handle rounding, small transfer amounts, empty vaults, and insufficient balances gracefully. |
| 9 | Tests | Include minimal tests demonstrating successful fee collection and fee distribution. |
|10 | Documentation | Provide a short README explaining the account architecture, PDA design, and key tradeoffs (a simple ASCII diagram is sufficient). |

---

## Evaluation Rubric

| Area | Weight |
|------|--------|
| Core correctness (transfer, fee collection, distribution) | 40% |
| PDA & account architecture (vault authority, seed design, clarity) | 25% |
| Safety & validation (account checks, authority rules, invariants) | 20% |
| Tests & edge case handling | 10% |
| Documentation clarity | 5% |

---

## Submission Instructions

1. Fork this repository.
2. Implement your solution on a feature branch.
3. Open a pull request against the `main` branch.
4. Include a brief PR description summarizing:
   - your approach
   - any assumptions or tradeoffs
   - anything you did not have time to complete

By submitting a pull request, you agree that the code may be reviewed for evaluation purposes only.

---

## Deliverables

- Anchor program source code
- Test file(s)
- README with architecture explanation
