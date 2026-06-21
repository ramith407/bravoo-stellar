use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, symbol_short};

#[contracttype]
#[derive(Clone)]
pub struct Schedule {
    pub beneficiary: Address,
    pub total: i128,
    pub start: u64,
    pub cliff: u64,
    pub duration: u64,
    pub released: i128,
}

#[contracttype]
#[derive(Clone)]
pub enum VestingKey {
    Schedule(u64),
    NextId,
}

#[contract]
pub struct Vesting;

#[contractimpl]
impl Vesting {
    pub fn create(env: Env, admin: Address, beneficiary: Address, total: i128, start: u64, cliff: u64, duration: u64) -> u64 {
        admin.require_auth();
        let id: u64 = env.storage().instance().get(&VestingKey::NextId).unwrap_or(1);
        let s = Schedule { beneficiary, total, start, cliff, duration, released: 0 };
        env.storage().persistent().set(&VestingKey::Schedule(id), &s);
        env.storage().instance().set(&VestingKey::NextId, &(id + 1));
        env.events().publish((symbol_short!("vesting"), symbol_short!("create")), id);
        id
    }

    pub fn vested(env: Env, id: u64, now: u64) -> i128 {
        let s: Schedule = env.storage().persistent().get(&VestingKey::Schedule(id)).unwrap();
        if now < s.start + s.cliff { return 0; }
        if now >= s.start + s.duration { return s.total; }
        let elapsed = now - s.start;
        (s.total * elapsed as i128) / s.duration as i128
    }

    pub fn release(env: Env, id: u64, now: u64) -> i128 {
        let mut s: Schedule = env.storage().persistent().get(&VestingKey::Schedule(id)).unwrap();
        s.beneficiary.require_auth();
        let total_vested = Self::vested(env.clone(), id, now);
        let claim = total_vested - s.released;
        assert!(claim > 0, "nothing to claim");
        s.released = total_vested;
        env.storage().persistent().set(&VestingKey::Schedule(id), &s);
        env.events().publish((symbol_short!("vesting"), symbol_short!("release")), (id, claim));
        claim
    }

    pub fn get(env: Env, id: u64) -> Schedule {
        env.storage().persistent().get(&VestingKey::Schedule(id)).unwrap()
    }
}
