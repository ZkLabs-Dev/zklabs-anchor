use anchor_lang::prelude::*;
use anchor_lang::solana_program::keccak;
declare_id!("ZkBnd111111111111111111111111111111111111111");

#[program]
pub mod zkbound {
    use super::*;

    pub fn bind_user(ctx: Context<BindUser>, commitment: [u8; 32], proof_data: Vec<u8>) -> Result<()> {
        let computed = keccak::hash(&proof_data);
        if computed.0 != commitment {
            return err!(ZkBoundError::InvalidProof);
        }

        let binding = &mut ctx.accounts.user_binding;
        if binding.initialized {
            return err!(ZkBoundError::AlreadyBound);
        }

        binding.authority = ctx.accounts.authority.key();
        binding.commitment = commitment;
        binding.bump = *ctx.bumps.get("user_binding").unwrap();
        binding.initialized = true;
        binding.created_at = Clock::get()?.unix_timestamp;

        emit!(BindingCreated {
            authority: binding.authority,
            commitment,
            ts: binding.created_at
        });

        Ok(())
    }

    pub fn update_binding(ctx: Context<UpdateBinding>, new_commitment: [u8; 32], proof_data: Vec<u8>) -> Result<()> {
        let computed = keccak::hash(&proof_data);
        if computed.0 != new_commitment {
            return err!(ZkBoundError::InvalidProof);
        }

        let binding = &mut ctx.accounts.user_binding;
        require!(binding.initialized, ZkBoundError::NotInitialized);
        require!(binding.authority == ctx.accounts.authority.key(), ZkBoundError::Unauthorized);

        binding.commitment = new_commitment;
        binding.updated_at = Some(Clock::get()?.unix_timestamp);

        emit!(BindingUpdated {
            authority: binding.authority,
            new_commitment,
            ts: binding.updated_at.unwrap()
        });

        Ok(())
    }

    pub fn verify_binding(ctx: Context<VerifyBinding>, proof_data: Vec<u8>) -> Result<()> {
        let binding = &ctx.accounts.user_binding;
        require!(binding.initialized, ZkBoundError::NotInitialized);

        let computed = keccak::hash(&proof_data);
        let matches = computed.0 == binding.commitment;

        emit!(BindingVerified {
            authority: binding.authority,
            matches
        });

        if matches {
            Ok(())
        } else {
            Err(error!(ZkBoundError::InvalidProof))
        }
    }
}

#[derive(Accounts)]
#[instruction(commitment: [u8;32])]
pub struct BindUser<'info> {
    #[account(
        init,
        payer = authority,
        space = UserBinding::LEN,
        seeds = [b"user-binding", authority.key().as_ref()],
        bump
    )]
    pub user_binding: Account<'info, UserBinding>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateBinding<'info> {
    #[account(
        mut,
        seeds = [b"user-binding", authority.key().as_ref()],
        bump = user_binding.bump,
        has_one = authority @ ZkBoundError::Unauthorized
    )]
    pub user_binding: Account<'info, UserBinding>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerifyBinding<'info> {
    #[account(
        seeds = [b"user-binding", user_binding.authority.as_ref()],
        bump = user_binding.bump,
    )]
    pub user_binding: Account<'info, UserBinding>,
}

#[account]
pub struct UserBinding {
    pub bump: u8,
    pub authority: Pubkey,
    pub commitment: [u8; 32],
    pub initialized: bool,
    pub created_at: i64,
    pub updated_at: Option<i64>,
}

impl UserBinding {
    pub const LEN: usize = 8 + 1 + 32 + 32 + 1 + 8 + 1 + 8;
}

#[event]
pub struct BindingCreated {
    pub authority: Pubkey,
    pub commitment: [u8; 32],
    pub ts: i64,
}

#[event]
pub struct BindingUpdated {
    pub authority: Pubkey,
    pub new_commitment: [u8; 32],
    pub ts: i64,
}

#[event]
pub struct BindingVerified {
    pub authority: Pubkey,
    pub matches: bool,
}

#[error_code]
pub enum ZkBoundError {
    #[msg("Proof does not match commitment")]
    InvalidProof,
    #[msg("User already has binding")]
    AlreadyBound,
    #[msg("Binding not initialized")]
    NotInitialized,
    #[msg("Unauthorized")]
    Unauthorized,
}
