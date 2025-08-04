use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::Config;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(mut, seeds = [b"vault", signer.key().as_ref()], bump)]
    pub vault: SystemAccount<'info>,

    #[account(init, payer = signer, seeds = [b"config", signer.key().as_ref()] ,bump, space = Config::INIT_SPACE)]
    pub config: Account<'info, Config>,

    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    pub fn initialize_vault(&mut self, amount: u64, bumps: &InitializeBumps) -> Result<()> {
        let cpi_program = self.system_program.to_account_info();
        let cpi_accounts = Transfer {
            from: self.signer.to_account_info(),
            to: self.vault.to_account_info(),
        };

        let ctx = CpiContext::new(cpi_program, cpi_accounts);

        self.config.set_inner(Config {
            house: self.signer.key(),
            house_edge: 200, // 2% 
            bump: bumps.config,
            vault_bump: bumps.vault,
        });

        transfer(ctx, amount)
    }
}
