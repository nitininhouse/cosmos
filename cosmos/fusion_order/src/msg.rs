use cosmwasm_std::{Addr, Uint128};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use cw20::Cw20ReceiveMsg;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    New {
        source_asset_info: AssetInfo,
        source_amount: Uint128,
        destination_asset: String,
        destination_recipient: String,
        chain_id: u64,
        hash: Vec<u8>,
        initial_destination_amount: Uint128,
        min_destination_amount: Uint128,
        decay_per_second: u64,
    },
    Cancel {
        order_id: String,
    },
    ResolverAcceptOrder {
        order_id: String,
    },
    Receive(Cw20ReceiveMsg),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetOrder { order_id: String },
    GetCurrentPrice { order_id: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct FusionOrderResponse {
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
    pub current_price: Uint128,
    pub auction_start_time: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub enum AssetInfo {
    Native { denom: String },
    Cw20 { contract_addr: Addr },
}
