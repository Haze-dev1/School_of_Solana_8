use crate::events::ToggleLockEvent;
use crate::state::Vault;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ToggleLock<'info> {
    #[account(mut, has_one = vault_authority)]
    pub vault: Account<'info, Vault>,

    pub vault_authority: Signer<'info>,
}

pub fn _toggle_lock(ctx: Context<ToggleLock>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;

    require_keys_eq!(
        vault.vault_authority,
        ctx.accounts.vault_authority.key(),
        ErrorCode::ConstraintSeeds
    );

    vault.locked = !vault.locked;

    emit!(ToggleLockEvent {
        vault: vault.key(),
        vault_authority: ctx.accounts.vault_authority.key(),
        locked: vault.locked,
    });

    Ok(())
}
