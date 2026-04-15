#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, symbol_short};

const COUNT_KEY: Symbol = symbol_short!("COUNT");

#[contract]
pub struct DummyContract;

#[contractimpl]
impl DummyContract {
    pub fn increment(env: Env) -> u32 {
        let count: u32 = env.storage().instance().get(&COUNT_KEY).unwrap_or(0);
        let new_count = count + 1;
        env.storage().instance().set(&COUNT_KEY, &new_count);
        new_count
    }

    pub fn get(env: Env) -> u32 {
        env.storage().instance().get(&COUNT_KEY).unwrap_or(0)
    }

    pub fn reset(env: Env) {
        env.storage().instance().set(&COUNT_KEY, &0u32);
    }
}
