use serde::{Deserialize, Serialize};
use schemars::JsonSchema;
use cosmwasm_std::Timestamp;

// These would typically be loaded from a constants contract or configuration
// Source Chain Timelocks
const SRC_FINALITY_LOCK: u64 = 12;
const SRC_WITHDRAWAL: u64 = 24;
const SRC_PUBLIC_WITHDRAWAL: u64 = 120;
const SRC_CANCELLATION: u64 = 180;
const SRC_PUBLIC_CANCELLATION: u64 = 240;

// Destination Chain Timelocks
const DST_FINALITY_LOCK: u64 = 12;
const DST_WITHDRAWAL: u64 = 24;
const DST_PUBLIC_WITHDRAWAL: u64 = 100;
const DST_CANCELLATION: u64 = 160;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, JsonSchema)]
pub enum ChainType {
    Source,
    Destination,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, JsonSchema)]
pub struct Timelock {
    pub created_at: Timestamp,
    pub chain_type: ChainType,
}

impl Timelock {
    pub fn new(chain_type: ChainType, created_at: Timestamp) -> Self {
        Self { created_at, chain_type }
    }

    pub fn get_phase(&self, current_time: Timestamp) -> u8 {
        let elapsed = current_time.seconds() - self.created_at.seconds();
        match self.chain_type {
            ChainType::Source => get_source_phase(elapsed),
            ChainType::Destination => get_destination_phase(elapsed),
        }
    }

    pub fn is_withdrawal_allowed(&self, current_time: Timestamp) -> bool {
        let phase = self.get_phase(current_time);
        match self.chain_type {
            ChainType::Source => phase == 1 || phase == 2,
            ChainType::Destination => phase == 1 || phase == 2,
        }
    }

    pub fn is_cancellation_allowed(&self, current_time: Timestamp) -> bool {
        let phase = self.get_phase(current_time);
        match self.chain_type {
            ChainType::Source => phase == 3 || phase == 4,
            ChainType::Destination => phase == 3,
        }
    }
}

fn get_source_phase(elapsed: u64) -> u8 {
    if elapsed < SRC_FINALITY_LOCK { 0 }
    else if elapsed < SRC_WITHDRAWAL { 1 }
    else if elapsed < SRC_PUBLIC_WITHDRAWAL { 2 }
    else if elapsed < SRC_CANCELLATION { 3 }
    else if elapsed < SRC_PUBLIC_CANCELLATION { 4 }
    else { 4 }
}

fn get_destination_phase(elapsed: u64) -> u8 {
    if elapsed < DST_FINALITY_LOCK { 0 }
    else if elapsed < DST_WITHDRAWAL { 1 }
    else if elapsed < DST_PUBLIC_WITHDRAWAL { 2 }
    else if elapsed < DST_CANCELLATION { 3 }
    else { 3 }
}
