pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("GhjgdfKjRizpVKU1AQ6fRJ8Q7txjTJRjFhacKw2LrfZc");

#[program]
pub mod solana_gpt_oracle_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.initialize_agent()
    }

    pub fn interact(ctx: Context<InteractWithAgent>, text: String) -> Result<()> {
        ctx.accounts.interact_with_agent(text)
    }

    pub fn update(ctx: Context<Update>, response: String) -> Result<()> {
        ctx.accounts.update_state(response)
    }
}
