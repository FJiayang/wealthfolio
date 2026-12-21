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
struct CreateAssetArgs {
    pub input: wealthfolio_core::assets::NewAsset,
}

business_tool!(CreateAsset, CreateAssetArgs, "create_asset",
    "Register an investment security or a manually priced custom investment, including its asset-owned providerConfig (preferred provider and symbol overrides). Existing asset events handle enrichment. Alternative assets are not accepted.",
    json!({"type":"object","properties":{"input":{"type":"object","properties":{"kind":{"type":"string","enum":["INVESTMENT"]},"name":{"type":"string"},"displayCode":{"type":"string"},"isActive":{"type":"boolean"},"quoteMode":{"type":"string","enum":["MARKET","MANUAL"]},"quoteCcy":{"type":"string"},"instrumentType":{"type":"string"},"instrumentSymbol":{"type":"string"},"instrumentExchangeMic":{"type":"string"},"providerId":{"type":"string"},"providerSymbol":{"type":"string"},"notes":{"type":"string"},"metadata":{"type":"object"},"providerConfig":{"type":["object","null"],"description":"Asset-owned provider routing configuration, including preferred_provider and overrides."}},"required":["kind","quoteMode","quoteCcy"]}},"required":["input"]}), [AgentScope::AssetsWrite], Write, |env, args| {
        if args.input.kind != wealthfolio_core::assets::AssetKind::Investment {
            return Err(AgentToolError::InvalidInput("Only investment assets can be registered here".into()));
        }
        output(env.asset_service().create_asset(args.input).await?)
    });

pub fn tools() -> Vec<Arc<dyn AgentTool>> {
    vec![Arc::new(CreateAsset)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_asset_advertises_provider_config_and_assets_write_scope() {
        let schema = CreateAsset.input_schema();
        assert_eq!(
            schema["properties"]["input"]["properties"]["providerConfig"]["type"],
            json!(["object", "null"])
        );
        assert_eq!(CreateAsset.required_scopes(), &[AgentScope::AssetsWrite]);
    }
}
