use serde::{Deserialize, Serialize};
use schemars::JsonSchema;
use cosmwasm_std::StdResult;
use sha1::{Sha1, Digest};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct HashLock {
    pub hash: Vec<u8>,
}

impl HashLock {
    pub fn new(hash: Vec<u8>) -> Self {
        // In a real implementation, we would validate the hash length
        Self { hash }
    }

    pub fn verify_secret(&self, secret: &[u8]) -> StdResult<bool> {
        let mut hasher = Sha1::new();
        hasher.update(secret);
        let secret_hash = hasher.finalize();
        Ok(self.hash == secret_hash.as_slice())
    }
}
