use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::Item;

use crate::msg::AssetInfo;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct FusionOrder {
    pub owner: Addr,
    pub source_asset_info: AssetInfo,
    pub source_amount: Uint128,
    pub destination_asset: String,
    pub destination_recipient: String,
    pub chain_id: u64,
    pub hash: Vec<u8>,
    pub initial_destination_amount: Uint128,
    pub min_destination_amount: Uint128,
    pub decay_per_second: u64,
    pub auction_start_time: u64,
}

pub const FUSION_ORDERS: Item<Vec<FusionOrder>> = Item::new("fusion_orders");
