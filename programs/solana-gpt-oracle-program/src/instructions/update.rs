use anchor_lang::prelude::*;
use solana_gpt_oracle::Identity;

use crate::SolPrice;

#[derive(Accounts)]
pub struct Update<'info> {
    /// CHECK: payer account
    #[account(mut)]
    pub payer: UncheckedAccount<'info>,

    /// CHECK: Checked in oracle program
    pub identity: Account<'info, Identity>,

    #[account(
        mut,
        seeds = [b"sol", payer.key().as_ref()],
        bump
    )]
    pub sol_price: Account<'info, SolPrice>,
}

impl<'info> Update<'info> {
    pub fn update_state(&mut self, response: String) -> Result<()> {

        if !self.identity.to_account_info().is_signer {
            return Err(ProgramError::InvalidAccountData.into());
        }

        msg!("Agent Response: {:?}", response);

        let response: String = response
            .trim()
            .trim_start_matches("```json")
            .trim_end_matches("```")
            .to_string();

        let parsed: serde_json::Value =
            serde_json::from_str(&response).unwrap_or_else(|_| serde_json::json!({}));

        let current_price = parsed["current_price"].as_u64().unwrap_or(0);

        msg!("Current price: {:?}", current_price);

        self.sol_price.set_inner(SolPrice {
            price: current_price,
            last_updated: Clock::get()?.unix_timestamp,
        });

        msg!("Current Solana price updated");

        Ok(())
    }
}
