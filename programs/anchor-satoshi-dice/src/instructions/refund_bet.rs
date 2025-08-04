use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{error::DiceError, Bet, Config};

#[derive(Accounts)]
pub struct RefundBet<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault", signer.key().as_ref()],
        bump
    )]
    pub vault: SystemAccount<'info>,

    #[account(
        mut,
        close = signer,
        seeds = [b"bet", vault.key().as_ref(), bet.seed.to_le_bytes().as_ref()],
        bump = bet.bump
    )]
    pub bet: Account<'info, Bet>,

    #[account(
        seeds = [b"config", signer.key().as_ref()],
        bump = config.bump
    )]
    pub config: Account<'info, Config>,

    pub system_program: Program<'info, System>,
}

impl<'info> RefundBet<'info> {
    pub fn refund_bet(&mut self, bumps: &RefundBetBumps) -> Result<()> {
        let current_slot = Clock::get()?.slot;

        require!(
            (self.bet.slot - current_slot) > 1000,
            DiceError::TimeoutNotReached
        );
        let accounts = Transfer {
            from: self.vault.to_account_info(),
            to: self.signer.to_account_info(),
        };

        let seeds = [b"vault", &self.signer.key().to_bytes()[..], &[bumps.vault]];
        let signer_seeds = &[&seeds[..]][..];

        let ctx = CpiContext::new_with_signer(
            self.system_program.to_account_info(),
            accounts,
            signer_seeds,
        );

        transfer(ctx, self.bet.amount)
    }
}
