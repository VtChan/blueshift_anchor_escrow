use anchor_lang::prelude::*;

/// Account to store all exchange terms
/// Includes the transaction creator, token information, and transaction terms
#[derive(InitSpace)]
#[account(discriminator = 1)]
pub struct Escrow {
    /// Random seed value used to generate a unique PDA (Program Derived Address)
    /// Allows the same user to create multiple different escrow transactions, each with a unique identifier
    pub seed: u64,

    /// Public key of the transaction creator
    pub maker: Pubkey,

    /// Public key of the token provided by the creator
    pub mint_a: Pubkey,

    /// Public key of the token the creator wishes to receive
    pub mint_b: Pubkey,

    /// Amount of token B expected to be received
    /// Must be greater than 0
    pub receive: u64,

    /// Bump seed used during PDA derivation, for re-deriving the same PDA address in subsequent operations
    /// Value range is 0-255
    pub bump: u8,
}