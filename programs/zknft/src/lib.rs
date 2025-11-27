use anchor_lang::prelude::*;
use anchor_lang::solana_program::keccak;
declare_id!("ZkNft1111111111111111111111111111111111111111");

#[program]
pub mod zknft {
    use super::*;

    pub fn commit_traits(ctx: Context<CommitTraits>, commitment: [u8;32]) -> Result<()> {
        let t = &mut ctx.accounts.trait_commit;
        require!(!t.initialized, ZkNftError::AlreadyInitialized);

        t.authority = ctx.accounts.authority.key();
        t.bump = *ctx.bumps.get("trait_commit").unwrap();
        t.commitment = commitment;
        t.initialized = true;
        t.created_at = Clock::get()?.unix_timestamp;

        emit!(TraitCommitted {
            authority: t.authority,
            commitment,
            ts: t.created_at
        });

        Ok(())
    }

    pub fn reveal_trait(ctx: Context<RevealTrait>, proof_data: Vec<u8>) -> Result<()> {
        let t = &mut ctx.accounts.trait_commit;
        require!(t.initialized, ZkNftError::NotInitialized);

        let computed = keccak::hash(&proof_data);
        require!(computed.0 == t.commitment, ZkNftError::InvalidProof);

        t.revealed = true;
        t.updated_at = Some(Clock::get()?.unix_timestamp);

        emit!(TraitRevealed {
            authority: t.authority,
            revealed: true
        });

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(commitment: [u8;32])]
pub struct CommitTraits<'info> {
    #[account(
        init,
        payer = authority,
        space = TraitCommit::LEN,
        seeds = [b"trait", authority.key().as_ref()],
        bump
    )]
    pub trait_commit: Account<'info, TraitCommit>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevealTrait<'info> {
    #[account(mut, seeds = [b"trait", trait_commit.authority.as_ref()], bump = trait_commit.bump)]
    pub trait_commit: Account<'info, TraitCommit>,
    pub authority: Signer<'info>,
}

#[account]
pub struct TraitCommit {
    pub bump: u8,
    pub authority: Pubkey,
    pub commitment: [u8;32],
    pub revealed: bool,
    pub initialized: bool,
    pub created_at: i64,
    pub updated_at: Option<i64>,
}

impl TraitCommit {
    pub const LEN: usize = 8 + 1 + 32 + 32 + 1 + 1 + 8 + 1 + 8;
}

#[event]
pub struct TraitCommitted {
    pub authority: Pubkey,
    pub commitment: [u8;32],
    pub ts: i64,
}

#[event]
pub struct TraitRevealed {
    pub authority: Pubkey,
    pub revealed: bool,
}

#[error_code]
pub enum ZkNftError {
    #[msg("Already initialized")]
    AlreadyInitialized,
    #[msg("Not initialized")]
    NotInitialized,
    #[msg("Invalid proof")]
    InvalidProof,
}
