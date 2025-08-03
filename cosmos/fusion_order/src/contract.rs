use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult, Uint128,
};
use cw20::Cw20ReceiveMsg;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg, FusionOrderResponse, AssetInfo};
use crate::state::{FUSION_ORDERS, FusionOrder};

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
        ExecuteMsg::New {
            source_asset_info,
            source_amount,
            destination_asset,
            destination_recipient,
            chain_id,
            hash,
            initial_destination_amount,
            min_destination_amount,
            decay_per_second,
        } => execute_new(
            deps,
            env,
            info,
            source_asset_info,
            source_amount,
            destination_asset,
            destination_recipient,
            chain_id,
            hash,
            initial_destination_amount,
            min_destination_amount,
            decay_per_second,
        ),
        ExecuteMsg::Cancel { order_id } => execute_cancel(deps, env, info, order_id),
        ExecuteMsg::ResolverAcceptOrder { order_id } => execute_resolver_accept_order(deps, env, info, order_id),
        ExecuteMsg::Receive(msg) => receive_cw20(deps, env, info, msg),
    }
}

pub fn execute_new(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    source_asset_info: AssetInfo,
    source_amount: Uint128,
    destination_asset: String,
    destination_recipient: String,
    chain_id: u64,
    hash: Vec<u8>,
    initial_destination_amount: Uint128,
    min_destination_amount: Uint128,
    decay_per_second: u64,
) -> Result<Response, ContractError> {
    // Validate inputs similar to original Aptos Move contract
    if source_amount.is_zero() {
        return Err(ContractError::OrderNotFound{}); // Using OrderNotFound as a placeholder for invalid amount
    }

    // Validate Dutch auction parameters
    if initial_destination_amount < min_destination_amount {
        return Err(ContractError::OrderNotFound{}); // Invalid auction parameters
    }

    if decay_per_second == 0 {
        return Err(ContractError::OrderNotFound{}); // Invalid decay rate
    }

    // Validate hash (should be 32 bytes for SHA-256)
    if hash.len() != 32 {
        return Err(ContractError::OrderNotFound{}); // Invalid hash length
    }

    // Validate destination recipient (should be 20 bytes for EVM address)
    if destination_recipient.len() != 42 && !destination_recipient.starts_with("0x") {
        return Err(ContractError::OrderNotFound{}); // Invalid EVM address format
    }

    let current_time = env.block.time.seconds();
    let order = FusionOrder {
        owner: info.sender.clone(),
        source_asset_info,
        source_amount,
        destination_asset: destination_asset.clone(),
        destination_recipient: destination_recipient.clone(),
        chain_id,
        hash,
        initial_destination_amount,
        min_destination_amount,
        decay_per_second,
        auction_start_time: current_time,
    };

    // Generate unique order ID combining block height and sender
    let order_id = format!("order_{}_{}", env.block.height, info.sender);
    let mut orders = FUSION_ORDERS.load(deps.storage).unwrap_or_default();
    orders.push(order);
    FUSION_ORDERS.save(deps.storage, &orders)?;

    // Calculate current price at creation time (should match initial price)
    let current_price = initial_destination_amount;

    Ok(Response::new()
        .add_attribute("method", "new_fusion_order")
        .add_attribute("order_id", &order_id)
        .add_attribute("owner", info.sender.to_string())
        .add_attribute("source_amount", source_amount.to_string())
        .add_attribute("destination_asset", &destination_asset)
        .add_attribute("destination_recipient", &destination_recipient)
        .add_attribute("chain_id", chain_id.to_string())
        .add_attribute("initial_destination_amount", initial_destination_amount.to_string())
        .add_attribute("min_destination_amount", min_destination_amount.to_string())
        .add_attribute("decay_per_second", decay_per_second.to_string())
        .add_attribute("auction_start_time", current_time.to_string())
        .add_attribute("current_price", current_price.to_string()))
}

pub fn execute_cancel(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    order_id: String,
) -> Result<Response, ContractError> {
    let mut orders = FUSION_ORDERS.load(deps.storage)?;
    
    // Find the order by matching the improved order ID format
    let order_index = orders.iter().position(|o| {
        format!("order_{}_{}", o.auction_start_time, o.owner) == order_id && o.owner == info.sender
    }).ok_or(ContractError::OrderNotFound{})?;
    
    let order = orders.remove(order_index);
    FUSION_ORDERS.save(deps.storage, &orders)?;

    Ok(Response::new()
        .add_attribute("method", "cancel_fusion_order")
        .add_attribute("order_id", &order_id)
        .add_attribute("owner", info.sender.to_string())
        .add_attribute("source_amount", order.source_amount.to_string()))
}

pub fn execute_resolver_accept_order(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    order_id: String,
) -> Result<Response, ContractError> {
    let mut orders = FUSION_ORDERS.load(deps.storage)?;
    let order_index = orders.iter().position(|o| {
        format!("order_{}_{}", o.auction_start_time, o.owner) == order_id // Improved ID matching
    }).ok_or(ContractError::OrderNotFound {})?;
    
    let order = &orders[order_index];
    
    // Calculate current Dutch auction price using exact same formula as original Aptos Move
    let current_time = env.block.time.seconds();
    let elapsed_time = current_time.saturating_sub(order.auction_start_time);
    let total_decay = elapsed_time.saturating_mul(order.decay_per_second);
    
    let current_price = if total_decay >= order.initial_destination_amount.u128() as u64 {
        // Price has decayed to or below minimum
        order.min_destination_amount
    } else {
        let price_after_decay = order.initial_destination_amount.saturating_sub(Uint128::from(total_decay));
        price_after_decay.max(order.min_destination_amount)
    };
    
    // Remove order from storage (it will be converted to escrow)
    let accepted_order = orders.remove(order_index);
    FUSION_ORDERS.save(deps.storage, &orders)?;
    
    Ok(Response::new()
        .add_attribute("method", "resolver_accept_order")
        .add_attribute("order_id", &order_id)
        .add_attribute("resolver", info.sender.to_string())
        .add_attribute("owner", accepted_order.owner.to_string())
        .add_attribute("current_price", current_price.to_string())
        .add_attribute("source_amount", accepted_order.source_amount.to_string())
        .add_attribute("destination_asset", &accepted_order.destination_asset)
        .add_attribute("destination_recipient", &accepted_order.destination_recipient)
        .add_attribute("chain_id", accepted_order.chain_id.to_string()))
}

pub fn receive_cw20(
    _deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    _cw20_msg: Cw20ReceiveMsg,
) -> Result<Response, ContractError> {
    // This would be used to handle CW20 token deposits for new orders
    // The logic would parse the message and call execute_new
    Ok(Response::default())
}


#[entry_point]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetOrder { order_id } => to_json_binary(&query_order(deps, env, order_id)?),
        QueryMsg::GetCurrentPrice { order_id } => to_json_binary(&query_current_price(deps, env, order_id)?),
    }
}

fn query_order(deps: Deps, env: Env, order_id: String) -> StdResult<FusionOrderResponse> {
    let orders = FUSION_ORDERS.load(deps.storage).unwrap_or_default();
    let order = orders.into_iter().find(|o| {
        format!("order_{}_{}", o.auction_start_time, o.owner) == order_id
    });

    if let Some(order) = order {
        // Calculate current Dutch auction price using same formula as original Aptos Move
        let current_time = env.block.time.seconds();
        let elapsed_time = current_time.saturating_sub(order.auction_start_time);
        let total_decay = elapsed_time.saturating_mul(order.decay_per_second);
        
        let current_price = if total_decay >= order.initial_destination_amount.u128() as u64 {
            // Price has decayed to or below minimum
            order.min_destination_amount
        } else {
            let price_after_decay = order.initial_destination_amount.saturating_sub(Uint128::from(total_decay));
            price_after_decay.max(order.min_destination_amount)
        };
        
        Ok(FusionOrderResponse {
            owner: order.owner,
            source_asset_info: order.source_asset_info,
            source_amount: order.source_amount,
            destination_asset: order.destination_asset,
            destination_recipient: order.destination_recipient,
            chain_id: order.chain_id,
            hash: order.hash,
            initial_destination_amount: order.initial_destination_amount,
            min_destination_amount: order.min_destination_amount,
            decay_per_second: order.decay_per_second,
            current_price,
            auction_start_time: order.auction_start_time,
        })
    } else {
        Err(cosmwasm_std::StdError::not_found("order"))
    }
}

fn query_current_price(deps: Deps, env: Env, order_id: String) -> StdResult<Uint128> {
    let orders = FUSION_ORDERS.load(deps.storage).unwrap_or_default();
    let order = orders.into_iter().find(|o| {
        format!("order_{}_{}", o.auction_start_time, o.owner) == order_id
    }).ok_or_else(|| cosmwasm_std::StdError::not_found("order"))?;

    // Calculate current Dutch auction price using exact same formula as original Aptos Move
    let current_time = env.block.time.seconds();
    let elapsed_time = current_time.saturating_sub(order.auction_start_time);
    let total_decay = elapsed_time.saturating_mul(order.decay_per_second);
    
    let current_price = if total_decay >= order.initial_destination_amount.u128() as u64 {
        // Price has decayed to or below minimum
        order.min_destination_amount
    } else {
        let price_after_decay = order.initial_destination_amount.saturating_sub(Uint128::from(total_decay));
        price_after_decay.max(order.min_destination_amount)
    };
    
    Ok(current_price)
}
