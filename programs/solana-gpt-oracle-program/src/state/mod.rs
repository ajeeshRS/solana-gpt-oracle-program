use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct SolPrice {
    pub price: u64,
    pub last_updated: i64,
}

#[account]
pub struct Agent {
    pub context: Pubkey,
}
