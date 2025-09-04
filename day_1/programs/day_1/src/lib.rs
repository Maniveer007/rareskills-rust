use anchor_lang::prelude::*;

declare_id!("HtbZLiZ1pjr6jDNkGK1EJQgiFs3vHD28Pf2FDUxzNogZ");

#[program]
pub mod day_1 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
