use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::Item;

use crate::msg::AssetInfo;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Escrow {
    pub from: Addr,
    pub to: Addr,
    pub resolver: Addr,
    pub asset_info: AssetInfo,
    pub amount: Uint128,
    pub chain_id: u64,
    pub timelock: Timelock,
    pub hashlock: HashLock,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Timelock {
    pub created_at: u64,
    pub finality_phase: u64,
    pub exclusive_phase: u64,
    pub private_cancellation_phase: u64,
    pub public_cancellation_phase: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct HashLock {
    pub hash: Vec<u8>,
}

pub const ESCROWS: Item<Vec<Escrow>> = Item::new("escrows");
