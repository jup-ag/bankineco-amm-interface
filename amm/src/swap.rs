use solana_pubkey::Pubkey;

use crate::constants::PROGRAM_ID;

pub fn vault_oracle_pda(vault: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"vault_oracle", vault.as_ref()], &PROGRAM_ID).0
}

pub fn fee_vault_pda(vault: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"VFEEVAULT", vault.as_ref()], &PROGRAM_ID).0
}

pub fn vault_tranche_pda(vault: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"vault_tranche", vault.as_ref()], &PROGRAM_ID).0
}
