use anchor_lang::prelude::*;
use anchor_lang::solana_program::keccak;
declare_id!("ZkVlt111111111111111111111111111111111111111");

#[program]
pub mod zkvaults {
    use super::*;

    pub fn open_vault(ctx: Context<OpenVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(!vault.initialized, ZkVaultError::AlreadyInitialized);

        vault.authority = ctx.accounts.authority.key();
        vault.bump = *ctx.bumps.get("vault").unwrap();
        vault.tvl = 0;
        vault.initialized = true;
        vault.created_at = Clock::get()?.unix_timestamp;

        emit!(VaultCreated {
            authority: vault.authority,
            vault: ctx.accounts.vault.key(),
            ts: vault.created_at
        });

        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(vault.initialized, ZkVaultError::NotInitialized);
        vault.tvl = vault.tvl.checked_add(amount).ok_or(error!(ZkVaultError::Overflow))?;

        emit!(Deposited {
            vault: ctx.accounts.vault.key(),
            amount
        });
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64, proof_data: Vec<u8>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(vault.initialized, ZkVaultError::NotInitialized);

        // simple proof check: keccak(proof_data) == stored_proof_commitment (if any)
        if vault.proof_commitment != [0u8;32] {
            let computed = keccak::hash(&proof_data);
            require!(computed.0 == vault.proof_commitment, ZkVaultError::InvalidProof);
        }

        vault.tvl = vault.tvl.checked_sub(amount).ok_or(error!(ZkVaultError::Underflow))?;

        emit!(Withdrew {
            vault: ctx.accounts.vault.key(),
            amount
        });
        Ok(())
    }

    pub fn set_proof_commitment(ctx: Context<SetProof>, commitment: [u8;32]) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(vault.authority == ctx.accounts.authority.key(), ZkVaultError::Unauthorized);
        vault.proof_commitment = commitment;
        vault.updated_at = Some(Clock::get()?.unix_timestamp);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct OpenVault<'info> {
    #[account(
        init,
        payer = authority,
        space = Vault::LEN,
        seeds = [b"vault", authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, seeds = [b"vault", vault.authority.as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, seeds = [b"vault", vault.authority.as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetProof<'info> {
    #[account(mut, seeds = [b"vault", vault.authority.as_ref()], bump = vault.bump, has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

#[account]
pub struct Vault {
    pub bump: u8,
    pub authority: Pubkey,
    pub tvl: u64,
    pub proof_commitment: [u8;32],
    pub initialized: bool,
    pub created_at: i64,
    pub updated_at: Option<i64>,
}

impl Vault {
    pub const LEN: usize = 8 + 1 + 32 + 8 + 32 + 1 + 8 + 1 + 8;
}

#[event]
pub struct VaultCreated {
    pub authority: Pubkey,
    pub vault: Pubkey,
    pub ts: i64,
}

#[event]
pub struct Deposited {
    pub vault: Pubkey,
    pub amount: u64,
}

#[event]
pub struct Withdrew {
    pub vault: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum ZkVaultError {
    #[msg("Vault already initialized")]
    AlreadyInitialized,
    #[msg("Vault not initialized")]
    NotInitialized,
    #[msg("Underflow")]
    Underflow,
    #[msg("Overflow")]
    Overflow,
    #[msg("Invalid proof")]
    InvalidProof,
    #[msg("Unauthorized")]
    Unauthorized,
}
