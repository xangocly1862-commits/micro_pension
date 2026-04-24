#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map};

#[contract]
pub struct MicroPension;

#[contractimpl]
impl MicroPension {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
        env.storage().instance().set(&"total_fund", &0u64);
        env.storage().instance().set(&"yield_rate", &0u64);
    }

    /// User contributes to their pension balance
    pub fn contribute(env: Env, user: Address, amount: u64) {
        user.require_auth();

        if amount == 0 {
            panic!("Amount must be greater than 0");
        }

        let mut balances: Map<Address, u64> = env
            .storage()
            .instance()
            .get(&"balances")
            .unwrap_or(Map::new(&env));

        let current_balance = balances.get(user.clone()).unwrap_or(0);
        balances.set(user.clone(), current_balance.saturating_add(amount));
        env.storage().instance().set(&"balances", &balances);

        let mut total_fund: u64 = env
            .storage()
            .instance()
            .get(&"total_fund")
            .unwrap_or(0);
        total_fund = total_fund.saturating_add(amount);
        env.storage().instance().set(&"total_fund", &total_fund);
    }

    /// Admin sets the annual yield rate in basis points (e.g., 500 = 5%)
    pub fn set_yield_rate(env: Env, rate: u64) {
        // Require auth from the admin - in production, this should check for admin authority
        // For now, we rely on the caller to be the admin
        env.storage().instance().set(&"yield_rate", &rate);
    }

    /// Get user's current pension balance
    pub fn get_balance(env: Env, user: Address) -> u64 {
        let balances: Map<Address, u64> = env
            .storage()
            .instance()
            .get(&"balances")
            .unwrap_or(Map::new(&env));
        balances.get(user).unwrap_or(0)
    }

    /// Get total pension fund
    pub fn get_total_pension_fund(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&"total_fund")
            .unwrap_or(0)
    }

    /// Get current yield rate in basis points
    pub fn get_yield_rate(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&"yield_rate")
            .unwrap_or(0)
    }
}
