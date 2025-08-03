use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult, Uint128, Addr, CosmosMsg, BankMsg, WasmMsg,
};
use cw20::Cw20ExecuteMsg;
use hashlock::HashLock as HashlockLib;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg, EscrowResponse, AssetInfo};
use crate::state::{ESCROWS, Escrow, HashLock, Timelock};

#[entry_point]
pub fn instantiate(
    _deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    _msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    Ok(Response::default())
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::NewFromResolver {
            recipient,
            asset_info,
            amount,
            chain_id,
            hash,
        } => execute_new_from_resolver(
            deps,
            env,
            info,
            recipient,
            asset_info,
            amount,
            chain_id,
            hash,
        ),
        ExecuteMsg::Withdraw { escrow_id, secret } => {
            execute_withdraw(deps, env, info, escrow_id, secret)
        }
        ExecuteMsg::Recover { escrow_id } => execute_recover(deps, env, info, escrow_id),
        _ => Err(ContractError::Unauthorized {}),
    }
}

pub fn execute_new_from_resolver(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    recipient: Addr,
    asset_info: AssetInfo,
    amount: Uint128,
    chain_id: u64,
    hash: Vec<u8>,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::InvalidAmount {});
    }

    // In a real implementation, we would verify the hash format
    // assert!(hash.len() == 32);

    let timelock = Timelock {
        created_at: env.block.time.seconds(),
        // These values would come from the constants contract or be part of the message
        finality_phase: 12,
        exclusive_phase: 24,
        private_cancellation_phase: 180,
        public_cancellation_phase: 240,
    };

    let hashlock = HashLock { hash };

    let escrow = Escrow {
        from: info.sender.clone(),
        to: recipient,
        resolver: info.sender.clone(),
        asset_info: asset_info.clone(),
        amount,
        chain_id,
        timelock,
        hashlock,
    };

    // In a real implementation, we would generate a unique ID
    let escrow_id = "escrow1".to_string();
    let mut escrows = ESCROWS.load(deps.storage).unwrap_or_default();
    escrows.push(escrow);
    ESCROWS.save(deps.storage, &escrows)?;

    Ok(Response::new()
        .add_attribute("method", "new_from_resolver")
        .add_attribute("escrow_id", escrow_id))
}

pub fn execute_withdraw(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    escrow_id: String,
    secret: Vec<u8>,
) -> Result<Response, ContractError> {
    let mut escrows = ESCROWS.load(deps.storage)?;
    let escrow_index = escrows.iter().position(|e| e.resolver == info.sender); // Simplified search
    
    if escrow_index.is_none() {
        return Err(ContractError::EscrowNotFound {});
    }
    
    let escrow_index = escrow_index.unwrap();
    let escrow = &escrows[escrow_index];

    if escrow.resolver != info.sender {
        return Err(ContractError::InvalidCaller {});
    }

    let elapsed = env.block.time.seconds() - escrow.timelock.created_at;
    if elapsed <= escrow.timelock.finality_phase || elapsed > escrow.timelock.exclusive_phase {
        return Err(ContractError::InvalidPhase {});
    }

    // Hashlock verification
    let hashlock_lib = HashlockLib::new(escrow.hashlock.hash.clone());
    if !hashlock_lib.verify_secret(&secret)? {
        return Err(ContractError::InvalidSecret {});
    }

    let transfer_msg = match &escrow.asset_info {
        AssetInfo::Native { denom } => CosmosMsg::Bank(BankMsg::Send {
            to_address: escrow.to.to_string(),
            amount: vec![cosmwasm_std::coin(escrow.amount.u128(), denom)],
        }),
        AssetInfo::Cw20 { contract_addr } => CosmosMsg::Wasm(WasmMsg::Execute {
            contract_addr: contract_addr.to_string(),
            msg: to_json_binary(&Cw20ExecuteMsg::Transfer {
                recipient: escrow.to.to_string(),
                amount: escrow.amount,
            })?,
            funds: vec![],
        }),
    };

    escrows.remove(escrow_index);
    ESCROWS.save(deps.storage, &escrows)?;

    Ok(Response::new()
        .add_message(transfer_msg)
        .add_attribute("method", "withdraw")
        .add_attribute("escrow_id", escrow_id))
}

pub fn execute_recover(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    escrow_id: String,
) -> Result<Response, ContractError> {
    let mut escrows = ESCROWS.load(deps.storage)?;
    let escrow_index = escrows.iter().position(|e| e.resolver == info.sender); // Simplified search

    if escrow_index.is_none() {
        return Err(ContractError::EscrowNotFound {});
    }

    let escrow_index = escrow_index.unwrap();
    let escrow = &escrows[escrow_index];

    let elapsed = env.block.time.seconds() - escrow.timelock.created_at;
    if elapsed <= escrow.timelock.private_cancellation_phase {
        return Err(ContractError::InvalidPhase {});
    }

    if escrow.resolver != info.sender {
        return Err(ContractError::InvalidCaller {});
    }

    let transfer_msg = match &escrow.asset_info {
        AssetInfo::Native { denom } => CosmosMsg::Bank(BankMsg::Send {
            to_address: escrow.from.to_string(),
            amount: vec![cosmwasm_std::coin(escrow.amount.u128(), denom)],
        }),
        AssetInfo::Cw20 { contract_addr } => CosmosMsg::Wasm(WasmMsg::Execute {
            contract_addr: contract_addr.to_string(),
            msg: to_json_binary(&Cw20ExecuteMsg::Transfer {
                recipient: escrow.from.to_string(),
                amount: escrow.amount,
            })?,
            funds: vec![],
        }),
    };

    escrows.remove(escrow_index);
    ESCROWS.save(deps.storage, &escrows)?;

    Ok(Response::new()
        .add_message(transfer_msg)
        .add_attribute("method", "recover")
        .add_attribute("escrow_id", escrow_id))
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetEscrow { escrow_id } => to_json_binary(&query_escrow(deps, escrow_id)?),
    }
}

fn query_escrow(deps: Deps, escrow_id: String) -> StdResult<EscrowResponse> {
    let escrows = ESCROWS.load(deps.storage).unwrap_or_default();
    let escrow = escrows.into_iter().find(|e| e.resolver.to_string() == escrow_id); // Simplified search

    if let Some(escrow) = escrow {
        Ok(EscrowResponse {
            from: escrow.from,
            to: escrow.to,
            resolver: escrow.resolver,
            asset_info: escrow.asset_info,
            amount: escrow.amount,
            chain_id: escrow.chain_id,
            timelock: escrow.timelock,
            hashlock: escrow.hashlock,
        })
    } else {
        Err(cosmwasm_std::StdError::not_found("escrow"))
    }
}
