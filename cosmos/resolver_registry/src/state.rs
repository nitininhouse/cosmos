use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use cosmwasm_std::Addr;
use cw_storage_plus::{Item, Map};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Resolver {
    pub address: Addr,
    pub is_active: bool,
}

pub const ADMIN: Item<Addr> = Item::new("admin");
pub const RESOLVERS: Map<&Addr, Resolver> = Map::new("resolvers");
