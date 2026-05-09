use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod pluto_program {
    use super::*;

    pub fn send_with_memo(
        ctx: Context<SendWithMemo>,
        amount_lamports: u64,
        memo: String,
    ) -> Result<()> {
        require!(memo.len() <= 256, PlutoError::MemoTooLong);
        require!(amount_lamports > 0, PlutoError::ZeroAmount);

        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.sender.key(),
            &ctx.accounts.recipient.key(),
            amount_lamports,
        );

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.sender.to_account_info(),
                ctx.accounts.recipient.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        emit!(PaymentSent {
            sender: ctx.accounts.sender.key(),
            recipient: ctx.accounts.recipient.key(),
            amount_lamports,
            memo: memo.clone(),
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("Pluto payment: {} lamports | memo: {}", amount_lamports, memo);
        Ok(())
    }

    pub fn record_payment(
        ctx: Context<RecordPayment>,
        amount_lamports: u64,
        memo: String,
        recipient: Pubkey,
    ) -> Result<()> {
        require!(memo.len() <= 256, PlutoError::MemoTooLong);

        let record = &mut ctx.accounts.payment_record;
        record.sender = ctx.accounts.sender.key();
        record.recipient = recipient;
        record.amount_lamports = amount_lamports;
        record.memo = memo;
        record.timestamp = Clock::get()?.unix_timestamp;
        record.bump = ctx.bumps.payment_record;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct SendWithMemo<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,
    /// CHECK: recipient is any valid pubkey
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(amount_lamports: u64, memo: String, recipient: Pubkey)]
pub struct RecordPayment<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(
        init,
        payer = sender,
        space = PaymentRecord::LEN,
        seeds = [
            b"payment",
            sender.key().as_ref(),
            &Clock::get().unwrap().unix_timestamp.to_le_bytes(),
        ],
        bump
    )]
    pub payment_record: Account<'info, PaymentRecord>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct PaymentRecord {
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub amount_lamports: u64,
    pub timestamp: i64,
    pub bump: u8,
    pub memo: String,
}

impl PaymentRecord {
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 1 + 4 + 256;
}

#[event]
pub struct PaymentSent {
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub amount_lamports: u64,
    pub memo: String,
    pub timestamp: i64,
}

#[error_code]
pub enum PlutoError {
    #[msg("Memo must be 256 characters or fewer")]
    MemoTooLong,
    #[msg("Payment amount must be greater than zero")]
    ZeroAmount,
}