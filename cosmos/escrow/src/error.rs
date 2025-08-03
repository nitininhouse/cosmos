use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized")]
    Unauthorized {},

    #[error("Invalid phase")]
    InvalidPhase {},

    #[error("Invalid caller")]
    InvalidCaller {},

    #[error("Invalid secret")]
    InvalidSecret {},

    #[error("Invalid amount")]
    InvalidAmount {},

    #[error("Escrow not found")]
    EscrowNotFound {},
}
