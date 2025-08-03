use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Timelock {
    pub created_at: u64,
    pub finality_phase: u64,
    pub exclusive_phase: u64,
    pub private_cancellation_phase: u64,
    pub public_cancellation_phase: u64,
}
