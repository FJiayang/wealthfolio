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
struct ListImportTemplatesArgs {}

business_tool!(
    ListImportTemplates,
    ListImportTemplatesArgs,
    "list_import_templates",
    "Read saved CSV import templates. Does not import activities or manage broker synchronization.",
    json!({"type":"object","properties":{},"required":[]}),
    [AgentScope::ActivitiesRead],
    Read,
    |env, args| {
        let _ = args;
        output(
            env.activity_service()
                .list_import_templates()?
                .into_iter()
                .filter(|t| {
                    matches!(
                        t.kind,
                        wealthfolio_core::activities::TemplateKind::CsvActivity
                            | wealthfolio_core::activities::TemplateKind::CsvHoldings
                    )
                })
                .collect::<Vec<_>>(),
        )
    }
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GetImportTemplateArgs {
    pub id: String,
}

business_tool!(GetImportTemplate, GetImportTemplateArgs, "get_import_template",
    "Read a saved CSV import template by ID. Does not import activities or manage broker synchronization.",
    json!({"type":"object","properties":{"id":{"type":"string"}},"required":["id"]}), [AgentScope::ActivitiesRead], Read, |env, args| {
        let template = env.activity_service().get_import_template(args.id)?;
        if !matches!(template.kind, wealthfolio_core::activities::TemplateKind::CsvActivity | wealthfolio_core::activities::TemplateKind::CsvHoldings) {
            return Err(AgentToolError::InvalidInput("Only CSV import templates are available".into()));
        }
        output(template)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveImportTemplateArgs {
    pub input: wealthfolio_core::activities::ImportTemplateData,
}

business_tool!(SaveImportTemplate, SaveImportTemplateArgs, "save_import_template",
    "Save CSV import configuration through existing validation. Broker synchronization profiles and connection configuration are excluded.",
    json!({"type":"object","properties":{"input":{"type":"object","properties":{"name":{"type":"string"},"fieldMappings":{"type":"object","additionalProperties":{"oneOf":[{"type":"string"},{"type":"array","items":{"type":"string"}}]}},"activityMappings":{"type":"object","additionalProperties":{"type":"array","items":{"type":"string"}}},"symbolMappings":{"type":"object","additionalProperties":{"type":"string"}},"accountMappings":{"type":"object","additionalProperties":{"type":"string"}},"symbolMappingMeta":{"type":"object","additionalProperties":{"type":"object","properties":{"exchangeMic":{"type":"string"},"symbolName":{"type":"string"},"quoteCcy":{"type":"string"},"instrumentType":{"type":"string"},"quoteMode":{"type":"string"}}}},"parseConfig":{"type":"object","properties":{"delimiter":{"type":"string"},"quoteChar":{"type":"string"},"dateFormat":{"type":"string"},"decimalSeparator":{"type":"string"},"thousandsSeparator":{"type":"string"},"defaultCurrency":{"type":"string"},"headerRowIndex":{"type":"integer"},"skipTopRows":{"type":"integer"},"skipBottomRows":{"type":"integer"},"hasHeaderRow":{"type":"boolean"},"skipEmptyRows":{"type":"boolean"}}},"id":{"type":"string"},"scope":{"type":"string","enum":["SYSTEM","USER"]},"kind":{"type":"string","enum":["CSV_ACTIVITY","CSV_HOLDINGS"]}},"required":["id","name","scope"]}},"required":["input"]}), [AgentScope::ActivitiesDraft, AgentScope::ActivitiesWrite], Write, |env, args| {
        if !matches!(args.input.kind, wealthfolio_core::activities::TemplateKind::CsvActivity | wealthfolio_core::activities::TemplateKind::CsvHoldings) {
            return Err(AgentToolError::InvalidInput("Only CSV import templates can be saved".into()));
        }
        output(env.activity_service().save_import_template(args.input).await?)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveAccountImportMappingArgs {
    pub input: wealthfolio_core::activities::ImportMappingData,
}

business_tool!(SaveAccountImportMapping, SaveAccountImportMappingArgs, "save_account_import_mapping",
    "Save CSV import configuration through existing validation. Broker synchronization profiles and connection configuration are excluded.",
    json!({"type":"object","properties":{"input":{"type":"object","properties":{"accountId":{"type":"string"},"contextKind":{"type":"string","enum":["CSV_ACTIVITY","CSV_HOLDINGS"]},"name":{"type":"string"},"templateId":{"type":"string"},"fieldMappings":{"type":"object","additionalProperties":{"oneOf":[{"type":"string"},{"type":"array","items":{"type":"string"}}]}},"activityMappings":{"type":"object","additionalProperties":{"type":"array","items":{"type":"string"}}},"symbolMappings":{"type":"object","additionalProperties":{"type":"string"}},"accountMappings":{"type":"object","additionalProperties":{"type":"string"}},"symbolMappingMeta":{"type":"object","additionalProperties":{"type":"object","properties":{"exchangeMic":{"type":"string"},"symbolName":{"type":"string"},"quoteCcy":{"type":"string"},"instrumentType":{"type":"string"},"quoteMode":{"type":"string"}}}},"parseConfig":{"type":"object","properties":{"delimiter":{"type":"string"},"quoteChar":{"type":"string"},"dateFormat":{"type":"string"},"decimalSeparator":{"type":"string"},"thousandsSeparator":{"type":"string"},"defaultCurrency":{"type":"string"},"headerRowIndex":{"type":"integer"},"skipTopRows":{"type":"integer"},"skipBottomRows":{"type":"integer"},"hasHeaderRow":{"type":"boolean"},"skipEmptyRows":{"type":"boolean"}}}},"required":["accountId"]}},"required":["input"]}), [AgentScope::ActivitiesDraft, AgentScope::ActivitiesWrite], Write, |env, args| {
        if !matches!(args.input.context_kind.as_str(), "CSV_ACTIVITY" | "CSV_HOLDINGS") {
            return Err(AgentToolError::InvalidInput("Only CSV import contexts are supported".into()));
        }
        output(env.activity_service().save_import_mapping(args.input).await?)
    });

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LinkAccountTemplateArgs {
    pub account_id: String,
    pub template_id: String,
    pub context_kind: String,
}

business_tool!(LinkAccountTemplate, LinkAccountTemplateArgs, "link_account_template",
    "Link an existing CSV template to an account and import context. Does not change broker synchronization profiles.",
    json!({"type":"object","properties":{"accountId":{"type":"string"},"templateId":{"type":"string"},"contextKind":{"type":"string","enum":["CSV_ACTIVITY","CSV_HOLDINGS"]}},"required":["accountId","templateId","contextKind"]}), [AgentScope::ActivitiesDraft, AgentScope::ActivitiesWrite], Write, |env, args| {
        if !matches!(args.context_kind.as_str(), "CSV_ACTIVITY" | "CSV_HOLDINGS") {
            return Err(AgentToolError::InvalidInput("Only CSV import contexts are supported".into()));
        }
        let template = env.activity_service().get_import_template(args.template_id.clone())?;
        if !matches!(template.kind, wealthfolio_core::activities::TemplateKind::CsvActivity | wealthfolio_core::activities::TemplateKind::CsvHoldings) {
            return Err(AgentToolError::InvalidInput("Only CSV templates can be linked".into()));
        }
        env.activity_service().link_account_template(args.account_id, args.template_id, args.context_kind).await?;
        output(json!({"saved": true}))
    });

pub fn tools() -> Vec<Arc<dyn AgentTool>> {
    vec![
        Arc::new(ListImportTemplates),
        Arc::new(GetImportTemplate),
        Arc::new(SaveImportTemplate),
        Arc::new(SaveAccountImportMapping),
        Arc::new(LinkAccountTemplate),
    ]
}
