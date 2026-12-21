//! MCP-only business tools. Domain services own validation and persistence.
use super::business_support::*;
use crate::{
    AgentEnvironment, AgentScope, AgentTool, AgentToolAccess, AgentToolError, AgentToolResult,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreatePortfolioArgs {
    pub input: wealthfolio_core::portfolios::NewPortfolio,
}

business_tool!(CreatePortfolio, CreatePortfolioArgs, "create_portfolio",
    "Save a named portfolio and its complete account membership. Omitted account memberships are removed; accounts and activities are not deleted.",
    json!({"type":"object","properties":{"input":{"type":"object","properties":{"name":{"type":"string"},"description":{"type":"string"},"sortOrder":{"type":"integer"},"accountIds":{"type":"array","items":{"type":"string"},"maxItems":100}},"required":["name","accountIds"]}},"required":["input"]}), [AgentScope::AccountsWrite], Write, |env, args| {
        output(env.portfolio_service().create_portfolio(args.input).await?)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdatePortfolioArgs {
    pub input: wealthfolio_core::portfolios::PortfolioUpdate,
}

business_tool!(UpdatePortfolio, UpdatePortfolioArgs, "update_portfolio_entry",
    "Save a named portfolio and its complete account membership. Omitted account memberships are removed; accounts and activities are not deleted.",
    json!({"type":"object","properties":{"input":{"type":"object","properties":{"name":{"type":"string"},"description":{"type":"string"},"sortOrder":{"type":"integer"},"accountIds":{"type":"array","items":{"type":"string"},"maxItems":100},"id":{"type":"string"}},"required":["id","name","accountIds"]}},"required":["input"]}), [AgentScope::AccountsWrite], Write, |env, args| {
        output(env.portfolio_service().update_portfolio(args.input).await?)
    });

pub fn tools() -> Vec<Arc<dyn AgentTool>> {
    vec![Arc::new(CreatePortfolio), Arc::new(UpdatePortfolio)]
}
