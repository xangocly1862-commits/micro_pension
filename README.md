# Project Title

Micro Pension – Retirement Savings Micro-Contributions on Stellar

## Project Vision

Micro Pension is a Soroban smart contract dApp built on the Stellar blockchain that enables users to make small, consistent pension contributions. It is designed to promote financial inclusion by allowing anyone to save for retirement with minimal amounts, while earning yield on their savings through a configurable annual yield rate.

---

## Description

A Soroban smart contract that allows users to contribute to their pension balance and earn yield on their savings. The contract maintains individual balances, a total pension fund, and an admin-configurable annual yield rate in basis points.

---

## Features

### 1. Micro-Contributions
- Users can contribute any amount to their pension balance
- Contributions are tracked per address on-chain
- Transparent, immutable record of all contributions

### 2. Yield Accumulation
- Admin can set annual yield rate in basis points (e.g., 500 = 5%)
- Yield is stored and can be applied programmatically

### 3. Balance Tracking
- Users can check their individual pension balance anytime
- Total pension fund is publicly viewable

### 4. Admin Controls
- Admin can set and update the yield rate
- Simple, focused contract logic for reliability

---

## Contract

- **Network**: Stellar Testnet
- **Contract Functions**:
  - `contribute(user, amount)` – Add to user's pension balance
  - `set_yield_rate(rate)` – Set annual yield rate in basis points (admin)
  - `get_balance(user)` – Get user's current balance
  - `get_total_pension_fund()` – Get total funds in pension
  - `get_yield_rate()` – Get current yield rate in basis points
- **Storage**:
  - `balances: Map<Address, u64>` – User balances
  - `total_fund: u64` – Total pension fund
  - `yield_rate: u64` – Annual yield rate in basis points

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CBMM4XTRVWAZN5SRE6LT5R5IBYOXC25FQCJA5BBZ5RH77UZWTX57GZNA](https://stellar.expert/explorer/testnet/tx/c0739a9f0ad6274f9d72e996914ae37cffe9ef36f2b857b7119dfcba8238641c)

![screenshot](https://i.ibb.co/B2VwH8dj/image.png)

---

## Future Scopes

### 1. Yield Calculation
- Implement on-chain yield accrual based on time and balance
- Automate yield distribution to user balances

### 2. Withdrawal Mechanism
- Add time-locked withdrawal function
- Penalize early withdrawals

### 3. Multi-Token Support
- Accept multiple Stellar tokens for contributions
- Convert contributions to a unified pension token

### 4. Frontend Dashboard
- Build a web interface for users to contribute and track balance
- Admin panel for yield rate management

### 5. Integration with Stellar AMM
- Route idle funds to liquidity pools for yield generation
- Share yield profits with depositors

### 6. Governance
- Allow token holders to vote on yield rate changes
- Decentralize admin control over time

---

## Profile

- **Name:** xangocly1862
