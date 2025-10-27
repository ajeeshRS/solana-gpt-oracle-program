use anchor_lang::prelude::*;
use solana_gpt_oracle::ContextAccount;

use crate::{Agent, ID, SolPrice, instruction};

#[derive(Accounts)]
pub struct InteractWithAgent<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Checked in oracle program
    #[account(mut)]
    pub interaction: AccountInfo<'info>,

    #[account(seeds = [b"agent"], bump)]
    pub agent: Account<'info, Agent>,

    #[account(
        seeds = [b"sol",payer.key().as_ref()],
        bump
    )]
    pub sol_price: Account<'info, SolPrice>,

    #[account(address = agent.context)]
    pub context_account: Account<'info, ContextAccount>,

    /// CHECK: Checked oracle id
    #[account(address = solana_gpt_oracle::ID)]
    pub oracle_program: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> InteractWithAgent<'info> {
    pub fn interact_with_agent(&mut self, text: String) -> Result<()> {
        let cpi_program = self.oracle_program.to_account_info();

        let cpi_accounts = solana_gpt_oracle::cpi::accounts::InteractWithLlm {
            payer: self.payer.to_account_info(),
            interaction: self.interaction.to_account_info(),
            context_account: self.context_account.to_account_info(),
            system_program: self.system_program.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

        let disc: [u8; 8] = instruction::Update::DISCRIMINATOR
            .try_into()
            .expect("Discriminator must be 8 bytes");
        solana_gpt_oracle::cpi::interact_with_llm(
            cpi_ctx,
            text,
            ID,
            disc,
            Some(vec![
                solana_gpt_oracle::AccountMeta {
                    pubkey: self.payer.to_account_info().key(),
                    is_signer: false,
                    is_writable: false,
                },
                solana_gpt_oracle::AccountMeta {
                    pubkey: self.sol_price.to_account_info().key(),
                    is_signer: false,
                    is_writable: true,
                },
            ]),
        )?;

        Ok(())
    }
}
