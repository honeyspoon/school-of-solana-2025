use crate::errors::VaultError;
//-------------------------------------------------------------------------------
use crate::events::WithdrawEvent;
use crate::state::Vault;
///
/// TASK: Implement the withdraw functionality for the on-chain vault
///
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
///
///-------------------------------------------------------------------------------
use anchor_lang::prelude::*;
use anchor_lang::solana_program::system_instruction::transfer;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,
    #[account(
        mut, 
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let vault_authority = &mut ctx.accounts.vault_authority;

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    if amount > vault.get_lamports() {
        return Err(VaultError::InsufficientBalance.into());
    }

    vault.sub_lamports(amount)?;
    vault_authority.add_lamports(amount)?;

    emit!(WithdrawEvent {
        amount,
        vault_authority: vault.vault_authority,
        vault: vault.key(),
    });

    Ok(())
}
