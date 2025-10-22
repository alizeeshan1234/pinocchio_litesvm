#![allow(unexpected_cfgs)]#![allow(unexpected_cfgs)]
use pinocchio::{
    ProgramResult,
    account_info::{AccountInfo, Ref, RefMut},
    instruction::Signer,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvars::{Sysvar, rent::Rent},
    *,
};
use pinocchio_pubkey::*;
use pinocchio_system::instructions::CreateAccount;

use pinocchio_token::{instructions::InitializeAccount3, state::TokenAccount};

declare_id!("7FdGMg1xVcDpji3YnsWgRFzsNud2rZ56r1Gi9yxkts1r");

entrypoint!(process_instruction);

#[repr(C)]
#[derive(Debug)]
pub struct Counter {
    pub count: u64,
}

impl Counter {
    pub const SIZE: usize = core::mem::size_of::<Counter>();

    pub fn from_account_info(accounts: &AccountInfo) -> Result<Ref<Self>, ProgramError> {
        if accounts.data_len() < Counter::SIZE {
            return Err(ProgramError::InvalidAccountData);
        };

        Ok(Ref::map(accounts.try_borrow_data()?, |data| unsafe {
            &*(data.as_ptr() as *const Self)
        }))
    }

    pub fn from_account_info_mut(accounts: &AccountInfo) -> Result<RefMut<Self>, ProgramError> {
        if accounts.data_len() < Counter::SIZE {
            return Err(ProgramError::InvalidAccountData);
        };

        Ok(RefMut::map(
            accounts.try_borrow_mut_data()?,
            |data| unsafe { &mut *(data.as_mut_ptr() as *mut Self) },
        ))
    }
}

#[repr(C)]
pub enum CounterInstructions {
    Initialize = 0,
    Increment = 1,
    Decrement = 2,
    InitializeTokenAccount = 3,
}

impl TryFrom<&u8> for CounterInstructions {
    type Error = ProgramError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(CounterInstructions::Initialize),
            1 => Ok(CounterInstructions::Increment),
            2 => Ok(CounterInstructions::Decrement),
            3 => Ok(CounterInstructions::InitializeTokenAccount),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
}

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let (ix_disc, instruction_data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match CounterInstructions::try_from(ix_disc)? {
        CounterInstructions::Initialize => initialize_counter(accounts)?,
        CounterInstructions::Increment => increment_counter(accounts)?,
        CounterInstructions::Decrement => decrement_counter(accounts)?,
        CounterInstructions::InitializeTokenAccount => initialize_token_account(accounts)?,
    };

    Ok(())
}

pub fn initialize_counter(accounts: &[AccountInfo]) -> ProgramResult {
    let [signer, counter, system_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    let (counter_pda, bump) =
        pubkey::find_program_address(&[b"counter", signer.key().as_ref()], &crate::ID);

    if *counter.key() != counter_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if counter.data_is_empty() {
        msg!("Initializing Counter Account!");

        let bump_ref = &[bump];
        let seeds = seeds!(b"counter", signer.key().as_ref(), bump_ref);
        let signer_seeds = Signer::from(&seeds);

        let lamports = Rent::get()?.minimum_balance(Counter::SIZE);

        CreateAccount {
            from: signer,
            to: counter,
            lamports: lamports,
            space: Counter::SIZE as u64,
            owner: &crate::ID,
        }
        .invoke_signed(&[signer_seeds])?;

        let mut counter_account = Counter::from_account_info_mut(counter)?;
        counter_account.count = 0;

        msg!("Counter Initialized Successfully!");
    } else {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    Ok(())
}

pub fn increment_counter(accounts: &[AccountInfo]) -> ProgramResult {
    let [signer, counter] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    let (counter_pda, bump) =
        pubkey::find_program_address(&[b"counter", signer.key().as_ref()], &crate::ID);

    if *counter.key() != counter_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if counter.data_is_empty() {
        return Err(ProgramError::UninitializedAccount);
    };

    let mut counter_account_info = Counter::from_account_info_mut(counter)?;
    counter_account_info.count = counter_account_info.count.checked_add(1).unwrap();

    msg!("Counter Incremented By 1");

    Ok(())
}

pub fn decrement_counter(accounts: &[AccountInfo]) -> ProgramResult {
    let [signer, counter] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    let (counter_pda, bump) =
        pubkey::find_program_address(&[b"counter", signer.key().as_ref()], &crate::ID);

    if *counter.key() != counter_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if counter.data_is_empty() {
        return Err(ProgramError::UninitializedAccount);
    };

    let mut counter_account_info = Counter::from_account_info_mut(counter)?;
    counter_account_info.count = counter_account_info.count.checked_sub(1).unwrap();

    msg!("Counter Decremented By 1");

    Ok(())
}

pub fn initialize_token_account(accounts: &[AccountInfo]) -> ProgramResult {
    let [signer, mint, token_account, system_program, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    let (token_account_pda, bump) = pubkey::find_program_address(
        &[b"token_account", signer.key().as_ref(), mint.key().as_ref()],
        &crate::ID,
    );

    if *token_account.key() != token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if token_account.data_is_empty() {
        msg!("Initializing Token Account!");

        let lamports = Rent::get()?.minimum_balance(TokenAccount::LEN);
        let bump_ref = &[bump];
        let seeds = seeds!(
            b"token_account",
            signer.key().as_ref(),
            mint.key().as_ref(),
            bump_ref
        );
        let signer_seeds = Signer::from(&seeds);

        CreateAccount {
            from: signer,
            to: token_account,
            lamports: lamports,
            space: TokenAccount::LEN as u64,
            owner: &pinocchio_token::ID,
        }
        .invoke_signed(&[signer_seeds.clone()])?;

        InitializeAccount3 {
            account: token_account,
            mint: mint,
            owner: signer.key(),
        }
        .invoke()?;

        msg!("Token Account Initialized Successfully!");
    } else {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    Ok(())
}

#[cfg(test)]
mod counter_testing {
    use litesvm::LiteSVM;
    use litesvm_token::{
        CreateAssociatedTokenAccount, CreateMint, MintTo,
        spl_token::{self, native_mint::DECIMALS},
    };
    use pinocchio::msg;
    use solana_sdk::{
        instruction::{AccountMeta, Instruction},
        pubkey::Pubkey,
        signature::{Keypair, Signer},
        transaction::Transaction,
    };

    #[test]
    fn initialize_counter() {
        let mut svm = LiteSVM::new();
        let program_id = Pubkey::new_from_array(crate::ID);
        let program_bytes = include_bytes!("../target/deploy/pinocchio_litesvm.so");
        svm.add_program(program_id, program_bytes);
        println!("Program ID: {}", program_id);

        let signer = Keypair::new();
        svm.airdrop(&signer.pubkey(), 10_000_000_000).unwrap();

        let (counter_pda, _bump) = Pubkey::find_program_address(
            &[b"counter", signer.pubkey().as_ref()], // Add signer pubkey!
            &program_id,
        );

        let instruction_data = vec![0u8];

        let initialize_instruction = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(signer.pubkey(), true),
                AccountMeta::new(counter_pda, false),
                AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
            ],
            data: instruction_data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[initialize_instruction],
            Some(&signer.pubkey()),
            &[&signer],
            svm.latest_blockhash(),
        );

        let result = svm.send_transaction(tx);
        println!("Transaction result: {:?}", result);
        result.unwrap();

        let counter_account = svm.get_account(&counter_pda).unwrap();
        println!("Counter PDA: {}", counter_pda);
        println!(
            "Counter account data length: {}",
            counter_account.data.len()
        );

        let count = u64::from_le_bytes(counter_account.data[0..8].try_into().unwrap());
        println!("Counter value: {}", count);
        assert_eq!(count, 0);
    }

    #[test]
    fn increment_counter() {
        let mut svm = LiteSVM::new();
        let program_id = Pubkey::new_from_array(crate::ID);
        let program_bytes = include_bytes!("../target/deploy/pinocchio_litesvm.so");
        svm.add_program(program_id, program_bytes);
        println!("Program ID: {}", program_id);

        let signer = Keypair::new();
        svm.airdrop(&signer.pubkey(), 10_000_000_000).unwrap();

        let (counter_pda, _bump) = Pubkey::find_program_address(
            &[b"counter", signer.pubkey().as_ref()], // Add signer pubkey!
            &program_id,
        );

        let initialize_instruction = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(signer.pubkey(), true),
                AccountMeta::new(counter_pda, false),
                AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
            ],
            data: vec![0u8], // 0 = Initialize
        };

        let tx = Transaction::new_signed_with_payer(
            &[initialize_instruction],
            Some(&signer.pubkey()),
            &[&signer],
            svm.latest_blockhash(),
        );
        svm.send_transaction(tx).unwrap();

        let increment_count_instruction_data = vec![1u8];

        let increment_count_instruction = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(signer.pubkey(), true),
                AccountMeta::new(counter_pda, false),
            ],
            data: increment_count_instruction_data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[increment_count_instruction],
            Some(&signer.pubkey()),
            &[&signer],
            svm.latest_blockhash(),
        );

        let result = svm.send_transaction(tx);
        println!("Transaction result: {:?}", result);
        result.unwrap();

        let counter_account = svm.get_account(&counter_pda).unwrap();
        println!("Counter PDA: {}", counter_pda);
        println!(
            "Counter account data length: {}",
            counter_account.data.len()
        );

        let count = u64::from_le_bytes(counter_account.data[0..8].try_into().unwrap());
        println!("Counter value: {}", count);
        assert_eq!(count, 1);
    }

    #[test]
    fn decrement_counter() {
        let mut svm = LiteSVM::new();
        let program_id = Pubkey::new_from_array(crate::ID);
        let program_bytes = include_bytes!("../target/deploy/pinocchio_litesvm.so");
        svm.add_program(program_id, program_bytes);
        println!("Program ID: {}", program_id);

        let signer = Keypair::new();
        svm.airdrop(&signer.pubkey(), 10_000_000_000).unwrap();

        let (counter_pda, _bump) = Pubkey::find_program_address(
            &[b"counter", signer.pubkey().as_ref()], // Add signer pubkey!
            &program_id,
        );

        let initialize_instruction = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(signer.pubkey(), true),
                AccountMeta::new(counter_pda, false),
                AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
            ],
            data: vec![0u8], // 0 = Initialize
        };

        let tx = Transaction::new_signed_with_payer(
            &[initialize_instruction],
            Some(&signer.pubkey()),
            &[&signer],
            svm.latest_blockhash(),
        );
        svm.send_transaction(tx).unwrap();

        let increment_count_instruction_data = vec![1u8];

        let increment_count_instruction = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(signer.pubkey(), true),
                AccountMeta::new(counter_pda, false),
            ],
            data: increment_count_instruction_data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[increment_count_instruction],
            Some(&signer.pubkey()),
            &[&signer],
            svm.latest_blockhash(),
        );

        svm.send_transaction(tx);

        let decrement_count_instruction_data = vec![2u8];

        let decrement_count_instruction = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(signer.pubkey(), true),
                AccountMeta::new(counter_pda, false),
            ],
            data: decrement_count_instruction_data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[decrement_count_instruction],
            Some(&signer.pubkey()),
            &[&signer],
            svm.latest_blockhash(),
        );

        let result = svm.send_transaction(tx);
        println!("Transaction result: {:?}", result);
        result.unwrap();

        let counter_account = svm.get_account(&counter_pda).unwrap();
        println!("Counter PDA: {}", counter_pda);
        println!(
            "Counter account data length: {}",
            counter_account.data.len()
        );

        let count = u64::from_le_bytes(counter_account.data[0..8].try_into().unwrap());
        println!("Counter value: {}", count);
        assert_eq!(count, 0);
    }

    #[test]
    fn initialize_token_account() {
        let mut svm = LiteSVM::new();
        let program_id = Pubkey::new_from_array(crate::ID);
        let program_bytes = include_bytes!("../target/deploy/pinocchio_litesvm.so");
        svm.add_program(program_id, program_bytes);
        println!("Program ID: {}", program_id);

        let signer = Keypair::new();
        svm.airdrop(&signer.pubkey(), 10_000_000_000).unwrap();

        let mint = CreateMint::new(&mut svm, &signer)
            .authority(&signer.pubkey())
            .decimals(DECIMALS)
            .send()
            .unwrap();

        let (counter_pda, _bump) = Pubkey::find_program_address(
            &[b"counter", signer.pubkey().as_ref()], // Add signer pubkey!
            &program_id,
        );

        let (token_account_pda, bump) = Pubkey::find_program_address(
            &[b"token_account", signer.pubkey().as_ref(), mint.as_ref()],
            &program_id,
        );

        let instruction_data = vec![3u8];

        let initialize_token_account_instruction = Instruction {
            program_id,
            accounts: vec![
                AccountMeta::new(signer.pubkey(), true),
                AccountMeta::new(mint, false),
                AccountMeta::new(token_account_pda, false),
                AccountMeta::new_readonly(solana_sdk::system_program::id(), false),
                AccountMeta::new_readonly(spl_token::id(), false),
            ],
            data: instruction_data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[initialize_token_account_instruction],
            Some(&signer.pubkey()),
            &[&signer],
            svm.latest_blockhash(),
        );
        svm.send_transaction(tx).unwrap();

        msg!("Token Account Created Successfully!");

        let token_account_info = svm.get_account(&token_account_pda).unwrap();
        println!("Token Account: {:?}", token_account_info);
    }
}
