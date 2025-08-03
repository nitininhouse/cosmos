use cosmwasm_std::Uint128;

pub const SAFETY_DEPOSIT_AMOUNT: Uint128 = Uint128::new(100_000);
pub const SOURCE_CHAIN_ID: u64 = 1;

// Source Chain Timelocks
pub const SRC_FINALITY_LOCK: u64 = 12;
pub const SRC_WITHDRAWAL: u64 = 24;
pub const SRC_PUBLIC_WITHDRAWAL: u64 = 120;
pub const SRC_CANCELLATION: u64 = 180;
pub const SRC_PUBLIC_CANCELLATION: u64 = 240;

// Destination Chain Timelocks
pub const DST_FINALITY_LOCK: u64 = 12;
pub const DST_WITHDRAWAL: u64 = 24;
pub const DST_PUBLIC_WITHDRAWAL: u64 = 100;
pub const DST_CANCELLATION: u64 = 160;
