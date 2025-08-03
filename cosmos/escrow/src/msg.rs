use cosmwasm_std::{Addr, Uint128};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use cw20::Cw20ReceiveMsg;

use crate::state::{HashLock, Timelock};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    NewFromOrder {
        fusion_order_id: String,
    },
    NewFromResolver {
        recipient: Addr,
        asset_info: AssetInfo,
        amount: Uint128,
        chain_id: u64,
        hash: Vec<u8>,
    },
    Withdraw {
        escrow_id: String,
        secret: Vec<u8>,
    },
    Recover {
        escrow_id: String,
    },
    Receive(Cw20ReceiveMsg),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetEscrow { escrow_id: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct EscrowResponse {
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
pub enum AssetInfo {
    Native { denom: String },
    Cw20 { contract_addr: Addr },
}
