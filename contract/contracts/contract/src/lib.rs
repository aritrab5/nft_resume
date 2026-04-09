#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String, Symbol, Vec};

#[contract]
pub struct NFTResumeContract;

#[derive(Clone)]
#[contracttype]
pub struct Resume {
    pub name: String,
    pub skills: String,
    pub experience: String,
    pub portfolio: String,
}

#[contracttype]
pub enum DataKey {
    Resume(u64),        // token_id → Resume
    Owner(u64),         // token_id → owner
    Balance(Address),   // owner → number of NFTs
    Counter,            // token counter
}

#[contractimpl]
impl NFTResumeContract {

    // Mint NFT Resume
    pub fn mint(env: Env, to: Address, resume: Resume) -> u64 {
        to.require_auth();

        let mut counter: u64 = env.storage().instance().get(&DataKey::Counter).unwrap_or(0);
        counter += 1;

        // Save Resume
        env.storage().instance().set(&DataKey::Resume(counter), &resume);

        // Set Owner
        env.storage().instance().set(&DataKey::Owner(counter), &to);

        // Update Balance
        let mut balance: u32 = env.storage().instance().get(&DataKey::Balance(to.clone())).unwrap_or(0);
        balance += 1;
        env.storage().instance().set(&DataKey::Balance(to.clone()), &balance);

        // Update Counter
        env.storage().instance().set(&DataKey::Counter, &counter);

        counter
    }

    // Get Resume by Token ID
    pub fn get_resume(env: Env, token_id: u64) -> Option<Resume> {
        env.storage().instance().get(&DataKey::Resume(token_id))
    }

    // Get Owner of NFT
    pub fn owner_of(env: Env, token_id: u64) -> Option<Address> {
        env.storage().instance().get(&DataKey::Owner(token_id))
    }

    // Transfer NFT
    pub fn transfer(env: Env, from: Address, to: Address, token_id: u64) {
        from.require_auth();

        let owner: Address = env.storage().instance().get(&DataKey::Owner(token_id)).unwrap();
        if owner != from {
            panic!("Not the owner");
        }

        env.storage().instance().set(&DataKey::Owner(token_id), &to);
    }
}