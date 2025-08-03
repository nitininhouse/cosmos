use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult, Addr,
};

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg, IsResolverResponse, IsActiveResolverResponse};
use crate::state::{ADMIN, RESOLVERS, Resolver};

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    ADMIN.save(deps.storage, &msg.admin)?;
    Ok(Response::default())
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::RegisterResolver { resolver } => {
            execute_register_resolver(deps, info, resolver)
        }
        ExecuteMsg::UnregisterResolver { resolver } => {
            execute_unregister_resolver(deps, info, resolver)
        }
        ExecuteMsg::ActivateResolver { resolver } => {
            execute_activate_resolver(deps, info, resolver)
        }
        ExecuteMsg::DeactivateResolver { resolver } => {
            execute_deactivate_resolver(deps, info, resolver)
        }
    }
}

pub fn execute_register_resolver(
    deps: DepsMut,
    info: MessageInfo,
    resolver: Addr,
) -> Result<Response, ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }
    if RESOLVERS.has(deps.storage, &resolver) {
        // In a real implementation, we would have a proper error for this
        return Err(ContractError::Unauthorized{}); 
    }
    let new_resolver = Resolver {
        address: resolver.clone(),
        is_active: true,
    };
    RESOLVERS.save(deps.storage, &resolver, &new_resolver)?;
    Ok(Response::default())
}

pub fn execute_unregister_resolver(
    deps: DepsMut,
    info: MessageInfo,
    resolver: Addr,
) -> Result<Response, ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }
    RESOLVERS.remove(deps.storage, &resolver);
    Ok(Response::default())
}

pub fn execute_activate_resolver(
    deps: DepsMut,
    info: MessageInfo,
    resolver: Addr,
) -> Result<Response, ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }
    RESOLVERS.update(deps.storage, &resolver, |res| match res {
        Some(mut r) => {
            r.is_active = true;
            Ok(r)
        }
        None => Err(ContractError::ResolverNotFound {}),
    })?;
    Ok(Response::default())
}

pub fn execute_deactivate_resolver(
    deps: DepsMut,
    info: MessageInfo,
    resolver: Addr,
) -> Result<Response, ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }
    RESOLVERS.update(deps.storage, &resolver, |res| match res {
        Some(mut r) => {
            r.is_active = false;
            Ok(r)
        }
        None => Err(ContractError::ResolverNotFound {}),
    })?;
    Ok(Response::default())
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::IsResolver { resolver } => to_json_binary(&query_is_resolver(deps, resolver)?),
        QueryMsg::IsActiveResolver { resolver } => to_json_binary(&query_is_active_resolver(deps, resolver)?),
    }
}

fn query_is_resolver(deps: Deps, resolver: Addr) -> StdResult<IsResolverResponse> {
    let is_resolver = RESOLVERS.has(deps.storage, &resolver);
    Ok(IsResolverResponse { is_resolver })
}

fn query_is_active_resolver(deps: Deps, resolver: Addr) -> StdResult<IsActiveResolverResponse> {
    let resolver = RESOLVERS.may_load(deps.storage, &resolver)?;
    let is_active_resolver = match resolver {
        Some(r) => r.is_active,
        None => false,
    };
    Ok(IsActiveResolverResponse { is_active_resolver })
}
