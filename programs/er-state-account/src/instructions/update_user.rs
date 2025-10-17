use anchor_lang::prelude::*;
use ephemeral_vrf_sdk::rnd::random_u8_with_range;

use crate::state::UserAccount;

#[derive(Accounts)]
pub struct UpdateUser<'info> {
    /// This check ensure that the vrf_program_identity (which is a PDA) is a singer
    /// enforcing the callback is executed by the VRF program trough CPI
    #[account(address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(mut)]
    pub user_account: Account<'info, UserAccount>,
}

impl<'info> UpdateUser<'info> {
    pub fn update(&mut self, randomness: [u8; 32]) -> Result<()> {
        let rnd_u8 = random_u8_with_range(&randomness, 1, 6);
        msg!("Consuming random number: {:?}", rnd_u8);

        self.user_account.data = rnd_u8 as u64;

        Ok(())
    }
}
