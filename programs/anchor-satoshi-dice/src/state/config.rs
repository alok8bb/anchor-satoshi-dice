#![allow(unexpected_cfgs)]
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config{
    pub house: Pubkey,
    pub house_edge: u16,
    pub bump: u8,
    pub vault_bump: u8
}
