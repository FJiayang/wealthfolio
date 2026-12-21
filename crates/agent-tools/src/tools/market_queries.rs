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
struct SearchSymbolArgs {
    pub query: String,
}

business_tool!(SearchSymbol, SearchSymbolArgs, "search_symbol",
    "Search configured enabled market data providers for a symbol. This may make provider requests but does not refresh holdings history.",
    json!({"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}), [AgentScope::HoldingsRead], Read, |env, args| {
        output(env.quote_service().search_symbol(&args.query).await?)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ResolveSymbolQuoteArgs {
    pub symbol: String,
    #[serde(default)]
    pub exchange_mic: Option<String>,
    #[serde(default)]
    pub instrument_type: Option<wealthfolio_core::assets::InstrumentType>,
    #[serde(default)]
    pub quote_ccy: Option<String>,
    #[serde(default)]
    pub provider_id: Option<String>,
    #[serde(default)]
    pub provider_symbol: Option<String>,
}

business_tool!(ResolveSymbolQuote, ResolveSymbolQuoteArgs, "resolve_symbol_quote",
    "Resolve a selected symbol through configured enabled providers. Does not refresh stored history or change provider settings.",
    json!({"type":"object","properties":{"symbol":{"type":"string"},"exchangeMic":{"type":"string"},"instrumentType":{"type":"string"},"quoteCcy":{"type":"string"},"providerId":{"type":"string"},"providerSymbol":{"type":"string"}},"required":["symbol"]}), [AgentScope::HoldingsRead], Read, |env, args| {
        output(env.quote_service().resolve_symbol_quote(&args.symbol, args.exchange_mic.as_deref(), args.instrument_type.as_ref(), args.quote_ccy.as_deref(), args.provider_id.as_deref(), args.provider_symbol.as_deref()).await?)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GetExchangesArgs {}

business_tool!(
    GetExchanges,
    GetExchangesArgs,
    "get_exchanges",
    "List the built-in exchange directory without network requests.",
    json!({"type":"object","properties":{},"required":[]}),
    [AgentScope::MarketDataRead],
    Read,
    |env, args| {
        let _ = (args, env);
        output(wealthfolio_market_data::get_exchange_list())
    }
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FetchDividendsArgs {
    pub symbol: String,
    #[serde(default)]
    pub exchange_mic: Option<String>,
    #[serde(default)]
    pub instrument_type: Option<wealthfolio_core::assets::InstrumentType>,
    #[serde(default)]
    pub quote_ccy: Option<String>,
    #[serde(default)]
    pub provider_id: Option<String>,
    #[serde(default)]
    pub start_date: Option<chrono::NaiveDate>,
    #[serde(default)]
    pub end_date: Option<chrono::NaiveDate>,
}

business_tool!(FetchDividends, FetchDividendsArgs, "fetch_dividends",
    "Query dividend events through configured enabled providers. Does not record activities or refresh price history.",
    json!({"type":"object","properties":{"symbol":{"type":"string"},"exchangeMic":{"type":"string"},"instrumentType":{"type":"string"},"quoteCcy":{"type":"string"},"providerId":{"type":"string"},"startDate":{"type":"string"},"endDate":{"type":"string"}},"required":["symbol"]}), [AgentScope::MarketDataRead], Read, |env, args| {
        output(env.quote_service().fetch_dividends(wealthfolio_core::quotes::FetchDividendsParams { symbol: args.symbol, exchange_mic: args.exchange_mic, instrument_type: args.instrument_type, quote_ccy: args.quote_ccy, preferred_provider: args.provider_id, start: args.start_date, end: args.end_date }).await?)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AddExchangeRateArgs {
    pub input: wealthfolio_core::fx::NewExchangeRate,
}

business_tool!(
    AddExchangeRate,
    AddExchangeRateArgs,
    "add_exchange_rate",
    "Add a manual exchange rate through the existing FX service.",
    json!({"type":"object","properties":{"input":{"type":"object","properties":{"fromCurrency":{"type":"string"},"toCurrency":{"type":"string"},"rate":{"oneOf":[{"type":"string"},{"type":"number"}]},"source":{"type":"string","enum":["MANUAL"]}},"required":["fromCurrency","toCurrency","rate","source"]}},"required":["input"]}),
    [AgentScope::MarketDataWrite],
    Write,
    |env, args| {
        if args.input.source != wealthfolio_core::quotes::constants::DATA_SOURCE_MANUAL {
            return Err(AgentToolError::InvalidInput(
                "Only manual exchange rates can be added".into(),
            ));
        }
        output(
            env.fx_service()
                .ok_or_else(|| AgentToolError::ExecutionFailed("fx_service is unavailable".into()))?
                .add_exchange_rate(args.input)
                .await?,
        )
    }
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdateExchangeRateArgs {
    pub from_currency: String,
    pub to_currency: String,
    pub rate: rust_decimal::Decimal,
}

business_tool!(
    UpdateExchangeRate,
    UpdateExchangeRateArgs,
    "update_exchange_rate",
    "Update a manual currency pair rate through the existing FX service.",
    json!({"type":"object","properties":{"fromCurrency":{"type":"string"},"toCurrency":{"type":"string"},"rate":{"oneOf":[{"type":"string"},{"type":"number"}]}},"required":["fromCurrency","toCurrency","rate"]}),
    [AgentScope::MarketDataWrite],
    Write,
    |env, args| {
        output(
            env.fx_service()
                .ok_or_else(|| AgentToolError::ExecutionFailed("fx_service is unavailable".into()))?
                .update_exchange_rate(&args.from_currency, &args.to_currency, args.rate)
                .await?,
        )
    }
);

pub fn tools() -> Vec<Arc<dyn AgentTool>> {
    vec![
        Arc::new(SearchSymbol),
        Arc::new(ResolveSymbolQuote),
        Arc::new(GetExchanges),
        Arc::new(FetchDividends),
        Arc::new(AddExchangeRate),
        Arc::new(UpdateExchangeRate),
    ]
}
