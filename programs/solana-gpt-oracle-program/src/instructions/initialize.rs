use std::sync::Arc;

use anchor_lang::prelude::*;
use solana_gpt_oracle::{cpi::create_llm_context, Counter};

use crate::{Agent, SolPrice};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + 32,
        seeds = [b"agent"],
        bump
    )]
    pub agent: Account<'info, Agent>,

    /// CHECK: Checked in oracle program
    #[account(mut)]
    pub llm_context: AccountInfo<'info>,

    #[account(mut)]
    pub counter: Account<'info, Counter>,

    #[account(
        init,
        payer = payer,
        space = 8 + SolPrice::INIT_SPACE,
        seeds = [b"sol",payer.key().as_ref()],
        bump
    )]
    pub sol_price: Account<'info, SolPrice>,

    pub system_program: Program<'info, System>,
    
    /// CHECK: Checked in oracle program
    #[account(address = solana_gpt_oracle::ID)]
    pub oracle_program: AccountInfo<'info>,
}

impl<'info> Initialize<'info> {
    pub fn initialize_agent(&mut self) -> Result<()> {
        const AGENT_DESC: &str =
                                "You are an AI agent called Sol Price Fetcher. Your sole job is to fetch live SOLana prices. \
                                Always provide answers in a valid JSON format with no extra characters. The format is: \
                                {\"reply\": \"your reply\", \"price\": current_price }, \
                                where current_price is the live SOL price as a number. Keep answers clear and concise.";

        self.agent.context = self.llm_context.key();

        let cpi_program = self.oracle_program.to_account_info();

        let cpi_accounts = solana_gpt_oracle::cpi::accounts::CreateLlmContext {
            payer: self.payer.to_account_info(),
            context_account: self.llm_context.to_account_info(),
            counter: self.counter.to_account_info(),
            system_program: self.system_program.to_account_info(),
        };

        let ctx = CpiContext::new(cpi_program, cpi_accounts);

        create_llm_context(ctx, AGENT_DESC.to_string())?;

        Ok(())
    }
}
