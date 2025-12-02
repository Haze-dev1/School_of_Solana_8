use crate::errors::VaultError;
use crate::events::WithdrawEvent;
use crate::state::Vault;
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = vault_authority)]
    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub vault_authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let vault_authority = &ctx.accounts.vault_authority;

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let vault_balance = **vault.to_account_info().lamports.borrow();
    if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    invoke(
        &system_instruction::transfer(&vault.key(), &vault_authority.key(), amount),
        &[vault.to_account_info(), vault_authority.to_account_info()],
    )?;

    emit!(WithdrawEvent {
        vault: vault.key(),
        vault_authority: vault_authority.key(),
        amount,
    });

    Ok(())
}
