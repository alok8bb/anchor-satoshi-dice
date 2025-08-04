use anchor_lang::{prelude::*, system_program::{transfer, Transfer}};

use crate::{Bet, Config};

#[derive(Accounts)]
#[instruction(seed:u128)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(mut, seeds = [b"vault", signer.key().as_ref()], bump = config.vault_bump)]
    pub vault: SystemAccount<'info>,

    #[account(
        seeds = [b"config", signer.key().as_ref()],
        bump = config.bump
    )]
    pub config: Account<'info, Config>,

    #[account(
        init,
        payer = signer,
        seeds = [b"bet", vault.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump,
        space = Bet::INIT_SPACE
    )]
    pub bet: Account<'info, Bet>,

    pub system_program: Program<'info, System>,
}

impl<'info> PlaceBet<'info> {
    pub fn place_bet(&mut self, seed: u128, amount: u64, roll:u8, bumps: &PlaceBetBumps) -> Result<()> {
        self.bet.set_inner(Bet {
            player: self.signer.key(),
            amount: amount,
            slot: Clock::get()?.slot,
            seed,
            roll,
            bump: bumps.bet,
        });
       
        let cpi_program = self.system_program.to_account_info();
        
        let cpi_accounts = Transfer { 
            from: self.signer.to_account_info(),
            to: self.vault.to_account_info()
        };
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, amount)
    }
}
