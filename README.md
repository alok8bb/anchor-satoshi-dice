# Anchor Satoshi Dice

A simple implementation of the classic **Satoshi Dice** game on Solana, built using the **Anchor framework** as part of the [@turbin3](https://twitter.com/turbin3) cohort.

---

## What is Satoshi Dice?

**Satoshi Dice** is one of the earliest and most iconic crypto games. Players send a bet along with a number between 1 and 100. If a randomly generated number is **less than the chosen number**, they win otherwise, they lose.

The lower the number you choose, the higher your payout, but the less likely you are to win. A house edge is applied to ensure profitability for the game host.

---

## ⚙️ How It Works (on Solana)

1. **Player calls `place_bet`** with:
   - a number (`roll`) between 2 and 100 (can't bet on 1)
   - a small SOL wager
   - a unique `seed`

2. **Bet account is created** with the wager and roll value, and SOL is transferred to a vault (house treasury).

3. **Later, the house calls `resolve_bet`**:
   - They include an **Ed25519 signature** of the bet, proving it was signed off-chain by the house.
   - On-chain code verifies this signature and derives a pseudo-random roll using `hash(signature)`.

4. **If the player wins**, SOL is paid out from the vault to the player.

5. The bet account is **closed** and rent is refunded.

---

## 📦 Accounts

### 1. `Bet`
A PDA that stores:
- `player`: address of the bettor
- `amount`: wagered SOL
- `slot`: when the bet was placed
- `roll`: the number chosen by the player
- `seed`: unique identifier
- `bump`: PDA bump

### 2. `vault`
The house treasury PDA — receives bets and sends payouts.

### 3. `player`
The user's wallet who placed the bet.

### 4. `house`
The signer of the Ed25519 message and recipient of house edge.

---

## 🛠️ Instructions

### ✅ `place_bet(seed: u128, roll: u8, amount: u64)`
- Player places a bet.
- Transfers SOL to the house vault.
- Creates a new `Bet` account with the player's guess and stake.

### 🎲 `resolve_bet(sig: &[u8])`
- Called by the house (or backend) to resolve the result.
- Expects an Ed25519 instruction before this in the transaction.
- Validates signature and uses it to compute a deterministic roll.
- If player wins, they receive payout.
- Closes the bet account and returns rent to player.

### 🔁 `refund_bet()`
- (Optional) Lets player reclaim their bet if it goes unresolved for too long (not implemented in all versions).

---

## 🔐 Randomness + Fairness

This contract uses **off-chain Ed25519 signatures** to provide **verifiable randomness**. The signed message is the serialized `Bet` struct. The program ensures:

- Only the authorized `house` can sign
- Signature must match the bet
- Roll is derived deterministically on-chain

---

