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
struct GetAssetLotsArgs {
    pub asset_id: String,
    #[serde(default)]
    pub include_snapshot_positions: Option<bool>,
}

business_tool!(GetAssetLots, GetAssetLotsArgs, "get_asset_lots",
    "Read transaction lots and optional holdings snapshot positions using the existing lot view service.",
    json!({"type":"object","properties":{"assetId":{"type":"string"},"includeSnapshotPositions":{"type":"boolean"}},"required":["assetId"]}), [AgentScope::HoldingsRead], Read, |env, args| {
        output(env.holdings_service().get_asset_lot_view(&args.asset_id, args.include_snapshot_positions.unwrap_or(false)).await?)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GetAlternativeHoldingsArgs {}

business_tool!(
    GetAlternativeHoldings,
    GetAlternativeHoldingsArgs,
    "get_alternative_holdings",
    "Read alternative assets and liabilities without changing their valuations.",
    json!({"type":"object","properties":{},"required":[]}),
    [AgentScope::HoldingsRead],
    Read,
    |env, args| {
        let _ = args;
        output(
            env.alternative_asset_service()
                .ok_or_else(|| {
                    AgentToolError::ExecutionFailed(
                        "alternative_asset_service is unavailable".into(),
                    )
                })?
                .get_alternative_holdings()?,
        )
    }
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GetLoanPaymentsArgs {
    pub asset_id: String,
}

business_tool!(
    GetLoanPayments,
    GetLoanPaymentsArgs,
    "get_loan_payments",
    "Read recorded payments associated with a loan.",
    json!({"type":"object","properties":{"assetId":{"type":"string"}},"required":["assetId"]}),
    [AgentScope::HoldingsRead],
    Read,
    |env, args| {
        output(
            env.alternative_asset_service()
                .ok_or_else(|| {
                    AgentToolError::ExecutionFailed(
                        "alternative_asset_service is unavailable".into(),
                    )
                })?
                .get_loan_payments(&args.asset_id)?,
        )
    }
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CalculateLoanArgs {
    pub request: wealthfolio_core::assets::loan::LoanCalculationRequest,
}

business_tool!(
    CalculateLoan,
    CalculateLoanArgs,
    "calculate_loan",
    "Calculate a loan schedule from supplied terms and recorded balances; never modifies a loan.",
    json!({"type":"object","properties":{"request":{"type":"object","properties":{"metadata":{"type":"object","description":"Existing loan asset metadata, including loan_projection and loan_events."},"balances":{"type":"array","items":{"type":"object","properties":{"date":{"type":"string"},"balance":{"type":"number"},"notes":{"type":"string"}},"required":["date","balance"]},"maxItems":100},"asOf":{"type":"string"},"payments":{"type":"array","items":{"type":"object","properties":{"activityId":{"type":"string"},"accountId":{"type":"string"},"date":{"type":"string"},"amount":{"type":"number"},"escrow":{"type":"number"},"appliesTo":{"type":"string","description":"extra for an extra repayment, or the instalment date as YYYY-MM-DD"}},"required":["activityId","date","amount"]},"maxItems":100}},"required":["metadata","balances","asOf"]}},"required":["request"]}),
    [AgentScope::FinancialPlanningRead],
    Read,
    |env, args| {
        let _ = env;
        output(wealthfolio_core::assets::loan::calculate_loan(
            &args.request,
        ))
    }
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RecalculateLoanArgs {
    pub request: wealthfolio_core::assets::loan::LoanRecalculationRequest,
}

business_tool!(
    RecalculateLoan,
    RecalculateLoanArgs,
    "recalculate_loan",
    "Solve a new loan payment from supplied balances and annual rate. This is a calculation only.",
    json!({"type":"object","properties":{"request":{"type":"object","properties":{"metadata":{"type":"object","description":"Existing loan asset metadata, including loan_projection and loan_events."},"balances":{"type":"array","items":{"type":"object","properties":{"date":{"type":"string"},"balance":{"type":"number"},"notes":{"type":"string"}},"required":["date","balance"]},"maxItems":100},"asOf":{"type":"string"},"payments":{"type":"array","items":{"type":"object","properties":{"activityId":{"type":"string"},"accountId":{"type":"string"},"date":{"type":"string"},"amount":{"type":"number"},"escrow":{"type":"number"},"appliesTo":{"type":"string","description":"extra for an extra repayment, or the instalment date as YYYY-MM-DD"}},"required":["activityId","date","amount"]},"maxItems":100},"annualRate":{"type":"number"}},"required":["metadata","balances","asOf","annualRate"]}},"required":["request"]}),
    [AgentScope::FinancialPlanningRead],
    Read,
    |env, args| {
        let _ = env;
        output(wealthfolio_core::assets::loan::recalculate_loan(
            &args.request,
        ))
    }
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewLoanTermsArgs {
    #[serde(default)]
    pub asset_id: Option<String>,
    pub setup: wealthfolio_core::assets::loan::LoanSetup,
}

business_tool!(
    PreviewLoanTerms,
    PreviewLoanTermsArgs,
    "preview_loan_terms",
    "Preview loan terms using existing service validation; does not save loan details.",
    json!({"type":"object","properties":{"assetId":{"type":"string"},"setup":{"type":"object","properties":{"originalAmount":{"type":"number"},"originationDate":{"type":"string"},"interestRate":{"type":"number"},"schedule":{"type":"object","properties":{"firstPaymentDate":{"type":"string"},"lastPaymentDate":{"type":"string"},"renewalMaturity":{"type":"string"},"paymentAccountId":{"type":"string"},"paymentAmount":{"type":"number"},"escrowAmount":{"type":"number"},"amortizationMonths":{"type":"integer"},"frequency":{"type":"string","enum":["monthly","biweekly","accelerated_biweekly"]},"interestMethod":{"type":"string","enum":["nominal_periodic","monthly","semiannual"]}},"required":["frequency"]}},"required":[]}},"required":["setup"]}),
    [AgentScope::FinancialPlanningRead, AgentScope::HoldingsRead],
    Read,
    |env, args| {
        output(
            env.alternative_asset_service()
                .ok_or_else(|| {
                    AgentToolError::ExecutionFailed(
                        "alternative_asset_service is unavailable".into(),
                    )
                })?
                .preview_loan_terms(args.asset_id.as_deref(), &args.setup)?,
        )
    }
);

pub fn tools() -> Vec<Arc<dyn AgentTool>> {
    vec![
        Arc::new(GetAssetLots),
        Arc::new(GetAlternativeHoldings),
        Arc::new(GetLoanPayments),
        Arc::new(CalculateLoan),
        Arc::new(RecalculateLoan),
        Arc::new(PreviewLoanTerms),
    ]
}
