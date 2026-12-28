# Fork release notes

Brief, cumulative release history for
[FJiayang/wealthfolio](https://github.com/FJiayang/wealthfolio). Each entry
lists changes from the preceding fork release, not the full upstream changelog.
Existing features remain supported unless an entry says otherwise.

Tags use `vMAJOR.MINOR.PATCH.REVISION`: the first three components identify the
upstream application version; the last is the fork revision, reset to 1 for a
new upstream version. Application manifests retain the three-component version.
See [fork maintenance](fork-maintenance.md) for provenance and publishing rules.
Historical `v3.10.0.1`–`v3.10.0.7` tags are migrated aliases, not new builds; a
Git tag alone does not establish Docker image availability.

## v3.14.1.1 — Unreleased

- Merge
  [upstream v3.14.1](https://github.com/wealthfolio/wealthfolio/releases/tag/v3.14.1),
  including activity type editing and account group ordering.
- Align benchmark openings on closed market days with the last positive close in
  the same currency within the prior ten days. Benchmark comparisons read saved
  quotes and report incomplete local coverage.
- Use the upstream staged quote updates and dividend currency handling with the
  fork's daily schedule, provider diagnostics, and FX history backfill.
- Retain the investment and spending add-on import slots. Dividend results can
  now include a currency.

## v3.14.0.1

- Merge
  [upstream v3.14.0](https://github.com/wealthfolio/wealthfolio/releases/tag/v3.14.0).
  Back up the database before upgrading. Asset logos move to shared image
  storage, and account performance gains account-currency valuations.
- Existing agent tokens retain their grants. Configuring public custom feeds
  requires the new `market-data:configure` permission. Duplicate/legacy fork MCP
  tools (including asset-logo shims, account/asset/snapshot/target/FX
  duplicates, and retired `trade-instructions:*` scope compatibility) are
  removed in favor of upstream v3.14.0 tools and validations.
- Benchmark comparisons use locally saved prices across charts. Fetch missing
  history manually or let the daily update fill it.

## v3.13.0.1

- Merge upstream 3.13.0 and the two subsequent main commits through
  `52008d76ecb38e70442d7786c662e7188d078f96`. See the
  [upstream release notes](https://github.com/wealthfolio/wealthfolio/releases/tag/v3.13.0)
  for new features and upgrade notes.
- Use the upstream implementations and permissions for overlapping quote-history
  and exchange-rate MCP tools. Upstream Spending reads are available to the
  in-app assistant under its data-access settings.
- Existing synced devices should all be upgraded before using recurring limits
  or contribution exclusions. Upstream changes the web holdings response and
  error format, and recalculates holdings on first launch.
- Follow upstream when activities, holdings or assets change: enrich new assets
  before the queued incremental market sync and recalculation. Price-only
  changes still recalculate from saved prices. The configurable daily batch
  remains available as an additional scheduled update.

## v3.12.0.2 — Unreleased

- Remove 26 overlapping fork MCP tools, their service extensions and old direct
  write paths. Use upstream Spending, rules, budgets, transfers and asset
  classification contracts; see the
  [tool migration table](architecture/mcp-capability-coverage.md#removed-fork-tools-and-upstream-replacements).
  Old names return unknown-tool errors. Existing tokens receive no new grants.
- Restrict retained taxonomy maintenance to persisted asset taxonomies,
  rejecting transaction taxonomies even when a request forges its scope. Retain
  independent Spending settings and event-type tools. Saving rules does not
  classify history; explicit upstream reruns preserve manual classifications and
  splits.
- Restore immediate targeted sync for provider-backed FX additions and history
  backfill before recalculation after base-currency changes. Manual FX changes
  and display-timezone changes recalculate locally. These operations do not use
  the daily attempt record.
- Retain the fork's daily time, schedule timezone, persisted attempt and
  existing startup/resume policy. Normal business events keep that policy; no
  additional upstream commits are integrated.
- Restore upstream enrichment name/currency precedence while retaining identity
  checks, metadata merging, initial enrichment, deduplication and atomic
  cleanup. Restore upstream AmountDisplay gain/loss behavior for the three
  balance fields and remove their CI exemptions.
- Remove the unused interval setting API, validation, types and translations.
  Historical database keys are ignored without migration. Remove unused fork
  translation keys and the no-op allocation alias.
- Preserve fork providers, request diagnostics, trade instructions, benchmark
  selection and addon import. Include the original local gitignore change with
  author and cherry-pick provenance; local helper files are not committed.

Architecture impact: required FX operations may request market data immediately,
using the existing job queue and lock. Daily scheduling remains an explicit fork
difference. Upstream MCP scopes, preview/commit and concurrent-write protection
apply. SQLite, SecretStore, provider opt-in and local asset resolution
boundaries remain unchanged; no new background task, retry or persisted state is
added.

Validation: focused results are recorded in the PR. Full checks, both frontend
builds and the deterministic browser matrix run in CI. Live market providers and
physical devices are not verified locally.

## v3.12.0.1

- Merge upstream main through `367615abd9db92a046b9d1fb65eb2c1ae33d8b47`,
  including v3.12.0 and the subsequent CSV delimiter, currency picker, updater
  and profile-timezone fixes. Application versions advance to 3.12.0.
- Adopt upstream trade amount preservation and currency rounding, AMFI
  identifier lookups, MOEX support, goal funding and performance changes. The
  web app hides its desktop-only menu bar setting.
- Use only upstream gain/loss colors. Remove the fork's retired setting,
  fallback reader, API field, validation and translations. Old fork-only color
  preferences are intentionally ignored without migration; profiles without
  upstream `gainColors` use its green-up default and can choose red-up again.
- Preserve compatible fork providers, daily synchronization, request
  diagnostics, trade instructions, benchmark selection and addon import handoff.
  Preserve the shared local manual asset resolver and isolated browser profile
  fixtures.
- Allow dropping a replacement CSV over the selected file, following upstream;
  drops remain blocked while parsing is in progress.
- Extend the existing image encryption checks with upstream read-only runtime,
  healthcheck and custom UID/GID checks, retaining fork-only GHCR publication.
- Move mobile stack focus to a page's heading when its data arrives after the
  transition, while preserving intentional field focus. Isolate dashboard and
  Spending browser fixtures; select the calendar's own account and clear
  securities filters before checking an unheld MOEX asset.

Architecture impact: adopt upstream domain behavior, provider search and the
MOEX provider migration, which adds a disabled source. Existing SQLite data,
user-entered prices, opt-in provider settings, SecretStore, daily scheduling and
asynchronous enrichment remain in their existing boundaries. No new worker,
retry mechanism or external data transmission is added by the merge adaptation.
Mobile focus observes the active page while its heading is loading, preserves
user focus changes and disconnects on completion or the next transition. Color
settings now expose only the upstream contract and retain its existing
device-sync behavior. No migration or legacy preference conversion is added.

Validation: 314 focused frontend tests, 520 focused Rust tests, 44 release and
encryption helper tests, and seven E2E launcher unit tests passed. Locale parity
(22 namespaces), changed-file formatting, focused frontend lint, release version
evolution and diff checks passed. Full tests, builds and browser suites belong
to PR CI; no live provider or physical-device checks were run locally. The CI
follow-up passed 34 focused mobile-stack unit tests and 11 related Chromium
cases with zero retries; the late-heading regression fails before the focus fix.
Signature baselines were independently reviewed before acceptance. The next CI
run passed all 270 application cases (two existing opt-in skips), but one WebKit
screenshot did not stabilize before its timeout; its final image was
byte-identical to the reviewed baseline. Bottom-sheet screenshot checks now
assert the exact final viewport edge before comparing pixels. No baseline,
tolerance, timeout or retry setting changes. Eight focused WebKit cases passed
against pre-change same-machine diagnostic snapshots with zero retries; Linux
pixel comparisons remain delegated to CI. Publication remains pending the
protected main merge and automatic release.

Retired color cleanup: 85 focused frontend tests, 21 core settings tests, nine
SQLite settings repository tests and 12 settings-update integration tests
passed. All locales (22 namespaces), changed-file formatting and focused lint
passed; lint reports six existing warnings outside the changed lines. The new
integration regression confirms retired saved values are ignored and omitted
from the settings response. Full runtime checks remain assigned to current CI.

## v3.11.0.19 — unreleased (CI pending)

- Create immutable fork tags automatically after a verified, protected main PR
  merge, using the version committed in the PR and explicitly dispatching Docker
  publication without a personal token.
- Validate release version evolution in required CI. Unchanged release metadata
  means a non-releasing PR; changed upstream application versions reset revision
  to 1, otherwise revisions increment by exactly one.
- Serialize image publication, protect exact image versions from replacement,
  and prevent an older build from moving `latest` backwards. Preserve parallel
  architecture builds and the existing encryption smoke gate.

Architecture impact: release orchestration and metadata only; application
behavior, provider calls, storage and security settings remain unchanged.

## v3.11.0.18 — 2026-10-30

- Integrate upstream main `2f234185`, including the merged localization work,
  editable API-key permissions, allocation worksheet, spending and theme
  updates. Preserve the fork's saved-security benchmark search, addon import
  handoff, native providers, diagnostics and synchronization features.
- Replace the fork MCP `calculate_rebalance_plan` tool with the upstream-model
  `generate_calculated_adjustments` and `calculate_allocation_worksheet` tools.
  Callers must migrate to the explicit account, cash and worksheet inputs; the
  old planner contract is not emulated. See the MCP capability coverage
  document.
- Use upstream gain/loss color controls. When the new setting is absent, read
  the existing fork color preference without migrating or writing user settings.
- Make host addon-import E2E coverage self-contained. Real fixture addon ZIPs
  now exercise installation, menu slots, draft handoff, cancellation and
  cleanup; external plugin-specific PDF/CSV parsing is not tested by the host
  suite.

Architecture impact: upstream domain and MCP worksheet contracts are
authoritative; worksheet tools remain read-only and never submit trades. Goal
summary valuation reads use the upstream service. Existing independent fork
features remain, and legacy color compatibility is read-only. No user prices or
addon data are deleted by this integration.

Validation: local frontend tests (5,162), Rust workspace tests (4,568; 33
existing ignored), formatting, lint, type checks, all locales, both frontend
builds and runtime checks passed. Net-worth (72) and addon-sandbox (15) browser
tests passed. Full application E2E was stopped when validation ownership moved
to CI; its partial run contained two failures and is not a passing full result.
Visual comparisons against the prior fork release include upstream-introduced
layout/theme changes, so they are not reported as fully passing. The feature PR
must pass the full CI gate before merging; no release tag has been published.

## v3.11.0.17 — 2026-10-30

- Keep existing securities visible in desktop and mobile benchmark searches,
  including securities whose symbols match a predefined benchmark. Selecting a
  saved security reuses its asset ID and existing registration flow.

Architecture impact: change frontend search filtering only. Provider routing,
benchmark persistence, daily synchronization and backend APIs stay unchanged.
Preset market identifiers are not corrected in this release.

Validation: seven focused tests passed, including desktop/mobile selection in
LTR/RTL. Type checks, frontend lint (with existing warnings), changed-file
formatting and diff checks passed. Browser validation was not run.

## v3.11.0.16 — 2026-10-28

- Restore the native import page's internal UI components and remove the shared
  import wizard exports from the host UI package. Addon wizard compositions now
  live in the addons repository's `packages/import-wizard-ui` and are bundled
  into the separately distributed plugin ZIPs.
- Upgrade the local Ant Fund PDF importer to 0.1.2 and unified statement
  importer to 0.1.3 together with this host. Older addon versions depend on the
  removed UI exports. Both plugins use Simplified Chinese and host theme tokens,
  with status cards, correctly sized editable rows and aligned narrow-screen
  columns.
- The Ant Fund addon also fixes its packaged font/CMap resource paths; files
  continue to be parsed locally through the existing host asset interface.

Architecture impact: move addon UI ownership out of the host while preserving
draft handoff, permission checks, route cleanup, leave protection, read-only
grid support and precise quantity input. Statement source metadata and
reconciliation, backend APIs, persistence, provider access and background
execution stay unchanged.

Validation: 44 focused host unit tests, addon/shared unit tests, both ZIP
checks, types, lint, formatting, translations and Web/Tauri frontend builds
passed. 25 browser cases passed across native CSV import, draft handoff, real
PDF and statement previews, desktop/mobile LTR/RTL, themes and the addon
sandbox. Three optional addon tests and native hardware validation were not run.

## v3.11.0.15 — 2026-10-28

- Add declarative `investment-import` and `spending-import` addon slots to the
  corresponding activity menus and mobile import pickers.
- Support import-only addons without sidebar entries, including lazy activation,
  disabled-entry removal, re-enabling, and uninstall cleanup.
- Connect the local Ant Fund PDF and unified statement importers to their
  respective investment and spending menus. Updated addon ZIPs are distributed
  separately and require this fork release for their menu entries.

Architecture impact: extend frontend contribution discovery and navigation only;
reuse existing addon routes, sandbox permissions and import/save workflows. No
new backend API, persistence, network access, background worker or retry
mechanism.

Validation: 35 focused host unit tests and five application E2E tests passed,
including desktop/mobile, LTR/RTL, addon lifecycle and host draft import. Type,
lint, translation, Web/Tauri frontend build and both addon package checks
passed.

## v3.11.0.14 — 2026-10-28

- Share the import wizard layout, upload, navigation, cancellation and result
  components between the host and local statement importers.
- Let the Ant Fund PDF addon hand normalized drafts to the host for asset
  resolution, validation, duplicate review and confirmed import. Keep unified
  statement provenance and reconciliation in its addon.
- Add route-scoped mobile leave protection and exact decimal quantity input.
  Preserve hidden rows when editing a filtered grid and protect locked cells.
- Keep application, SDK and UI versions at upstream 3.11.0; only the fork
  revision advances. These new addon APIs require this fork build.

Architecture impact: add frontend SDK and iframe bridges; reuse the host import
services. No new Rust API, database table, background worker or retry mechanism.

## v3.11.0.13 — 2026-10-27

- Restore initial provider metadata after asset creation through the existing
  asynchronous creation event flow. Newly created bonds receive their security
  terms without waiting for the daily batch; manual assets remain local-only.
- Share coordinator serialization with the scheduled pending-profile fallback,
  and record successful initial enrichment before the first quote sync so it is
  not fetched again unnecessarily. Preserve user-entered fields and existing
  provider validation and failure isolation.
- Remove asset quote state in the same transaction as asset deletion after
  validating activity constraints, preserving saved data when deletion fails.
- Retain the provider request detail page and all changes from v3.11.0.12.

Architecture impact: reuse the existing event worker, coordinator lock, profile
service and SQLite writer. Creation does not trigger global quote
synchronization or change automatic scheduling. No new worker, retry loop or
storage table.

## v3.11.0.12 — 2026-10-27

- Replace the request summary drawer with a dedicated provider request query
  page. Show individual security codes, operation, outcome, duration, HTTP
  status and safe error details, with complete business parameters in each row's
  detail drawer.
- Retain provider-and-day shortcuts, statistics timezone settings, cursor
  pagination and filters. Keep the detail action visible while scrolling wide
  tables, including on phones and in right-to-left layouts.

Architecture impact: desktop and Web read the existing profile-local diagnostic
service through thin application endpoints. Provider requests, credentials,
persistence, retention, retries and synchronization remain unchanged.

## v3.11.0.11 — 2026-10-27

- Complete missing display translations across supported locales for currency
  selection, asset metadata, performance explanations, AI and synchronization
  screens, settings, validation, notifications, and addon permission
  descriptions. Preserve saved identifiers and user-authored content.
- Integrate the localization branch and latest upstream changes, including theme
  support and reviewed spending workflows. Retain fork trade instructions,
  dual-mode synchronization, diagnostic translations, and the provider request
  diagnostics and query drawer released in v3.11.0.10.
- Adopt upstream MCP categorization-rule and spending-read contracts where names
  overlap, including filtered rule metadata and read-only budget access. Callers
  must use upstream input and output shapes. Retain the fork audit redaction for
  replaced tools.
- Require explicit `spending:read` and `budget:write` grants for the six
  retained fork budget mutation tools, matching upstream's independent budget
  permission. Existing tokens receive no additional grants automatically.
- Retain Docker-only automatic fork tag releases; native jobs remain disabled.

Architecture impact: localization reuses existing i18n boundaries. Integration
preserves fork features while adopting upstream business contracts and scope
separation; internal service adapters reuse the same service instances. No new
permission is silently granted, and audit privacy remains enforced.

## v3.11.0.10 — 2026-10-27

- Record provider-side security codes, explicitly selected business parameters,
  request duration, HTTP status and safe failure categories. Credentials,
  signing keys, authorization headers and raw response bodies are excluded.
- Expose paginated request diagnostics and daily counts through MCP with the
  existing `market-data:read` permission. Keep HTTP attempts and iFinD SDK calls
  separately identified; first-call SDK timing includes initialization.
- Move the request history query into a drawer opened from the market-data page
  toolbar. Clicking a built-in or custom provider's daily count selects that
  provider and today in the configured statistics timezone. Support narrow
  screens and right-to-left layouts.

Architecture impact: extend the existing profile-local SQLite event table and
writer; delete whole events after 30 rolling days, including their historical
counts. Older retained events have unavailable detail and unknown outcomes.
iFinD counts SDK calls rather than session HTTP traffic. Existing provider
routing, credentials, retries, quote persistence and sync boundaries are
preserved; diagnostic storage failures do not change provider results.

## v3.11.0.9 — 2026-10-26

- Add an Actions heading and per-row details, edit and delete menu. Allow
  content edits only while pending, support confirmed permanent deletion in any
  status, and show asset names beside codes using account-style badges.
- Make completion notes optional while keeping cancellation notes required.
  Prefill actual completion with current application-timezone time; clearing it
  uses server time at submission. Preserve unchanged deadlines at full
  precision.
- Expose the full instruction lifecycle through MCP, including editing, status
  changes, completion-time correction and deletion. Use one instruction write
  permission; existing creation grants remain compatible with unified writes,
  while read-only tokens cannot mutate instructions.

Architecture impact: UI and MCP reuse the shared local service and
version-checked writer. Content edits preserve identity and creation retry keys;
permanent deletion removes the record and its key. No schema migration, broker
orders, activity writes or device-sync expansion is introduced. Mutation
arguments remain audit-redacted.

## v3.11.0.8 — 2026-10-26

- Replace trade instruction cards with an activity-style grid, with buy/sell and
  expected completion date filters. Default to earliest expected completion
  first, with missing deadlines last; filtering and sorting run before
  pagination.
- Default to 20 instructions per page, offer 50 and 100, and remember the choice
  in profile-scoped browser preferences. Keep activity-page components
  unchanged.
- Freeze the final column with compact Start, Complete and Cancel actions,
  excluded from column visibility controls. Completion and cancellation retain
  required resolution notes and version checks; balances stay masked when
  copied.

Architecture impact: extend local instruction reads through the existing shared
adapter, Tauri and web paths. Preserve existing polling, status writes, provider
and synchronization boundaries, without a schema migration or new network calls.

## v3.11.0.7 — 2026-10-26

- Add goal-scoped trade instructions with account and asset snapshots, buy/sell
  direction, quantity or amount, optional limit price, notes and expected
  completion time. Instructions do not place broker orders or record activities.
- Let users start, complete or cancel instructions and correct actual completion
  time. Creation supports idempotent retries; status changes check record
  versions to prevent overwriting concurrent edits.
- Expose creation and reads through separately scoped MCP tools; execution
  status changes remain human-only. Reuse themed form controls, localized
  decimal input without losing precision, application timezones and balance
  privacy.

Architecture impact: instructions use a separate profile-local SQLite table and
existing writer, without device-sync outbox entries, Activity writes, manual
quote writes or portfolio recalculation. Manual asset resolution is shared with
activity entry. Deleting a goal also deletes its instructions. This release's
pre-release migration discards experimental instructions without goal links.

## v3.11.0.6 — 2026-10-25

- Replace automatic interval-based market updates with one daily attempt,
  defaulting to 22:00 Asia/Shanghai. Configure hours, minutes and an independent
  timezone in market-data settings. Old interval values remain stored but are no
  longer used.
- Startup and resume check today's schedule; missed runs are caught up only
  later the same day. Failed/interrupted batches need a manual retry that day.
- Activity, account and device-sync changes calculate from saved prices.
  Automatic metadata enrichment runs in the daily batch. Explicit refresh,
  search and data source testing remain available immediately.
- Save selected benchmarks in the securities catalog and update them daily
  without requiring holdings. Performance reads saved history and offers an
  explicit history fetch. Removing a chart comparison keeps the security;
  disable or delete it to stop updates. Unrecognized old selections must be
  selected again.
- Add a local-only recalculation action beside the existing history refresh
  actions.

Architecture impact: network scheduling moves to the shared core coordinator;
profile-local settings store the schedule, last automatic attempt and benchmark
IDs, without a schema migration or device-sync expansion. Existing provider
routing, credential storage, request counting and rate limiting remain in use.
This does not add exchange holiday calendars, system wakeups or daily quota
caps; multiple devices still consume shared provider quotas independently.

## v3.11.0.5 — 2026-10-24

- Add per-provider API request-attempt statistics, including custom sources,
  with daily totals and 7/30/90-day views. Failed requests count; cache hits and
  local lookups do not. Counts are application attempts, not provider billing.
- Include Futu signed HTTP attempts and iFinD MCP HTTP attempts, including
  initialization, stream reconnects and session cleanup, without counting
  individual events on an existing stream.
- Store profile-local UTC events and regroup history using an independent,
  configurable statistics timezone, defaulting to `Asia/Shanghai`. Both desktop
  and web use the same statistics service; events are not device-synced.
- Localize unchanged built-in allocation categories, spending/budget groups and
  event types across settings, forms, reports and assistant tools, plus the
  synthetic portfolio performance label and known holdings-only MWR explanation.
  Preserve custom or renamed labels, stored identities, editing values and
  report totals.

## v3.11.0.4

- Add opt-in [Futu](architecture/futu-market-data-provider.md) signed REST
  quotes and unadjusted daily history for supported US, HK and mainland
  stocks/ETFs; preserve provider settings when updating credentials.
- Add opt-in [Tonghuashun iFinD](architecture/ifind-market-data-provider.md) via
  its MCP service for supported A shares, listed/OTC funds, indices and HK/US
  shares. Supported operations vary by category; HK/US latest prices are the
  reported unadjusted close, not a promise of intraday quotes.

## v3.11.0.3

- Preserve provider failover when a historical segment fails, including invalid
  Eastmoney history status; reject malformed reserved identifiers before search.

## v3.11.0.2

- Replace the external HTTP service integration with built-in Eastmoney, Tencent
  and Sina providers, including exact security/fund lookup and automatic quote
  selection through existing priorities and fallbacks. No Python sidecar is
  needed; coverage varies by provider and operation.
- Migrate HTTP provider bindings/settings offline while preserving assets,
  transactions and stored quotes. See
  [native providers](architecture/native-market-data-providers.md) for migration
  details and limitations; news/statements are provider-layer only.

## v3.11.0.1

- Integrate upstream `v3.11.0` and retain compatible fork features; reset the
  fork revision to 1. Upstream functionality is documented in its
  [release](https://github.com/wealthfolio/wealthfolio/releases/tag/v3.11.0).
- Integrate API-key permission editing and frontend localization fixes, preserve
  user/CSV data, and restore Traditional Chinese sync-interval key parity.

## v3.10.0.8

- Establish four-component fork tags and Docker image versions, validate release
  identity, and document fork/upstream provenance and update limitations.

## v3.10.0.7

- Allow MCP asset creation/profile updates to maintain asset-owned provider
  preferences and symbol overrides. Global provider settings and credentials
  remain excluded; profile configuration updates use replacement semantics.

## v3.10.0.6

- Configure scheduled market-data sync at 1/6/12/24-hour intervals (default: 6);
  startup and manual sync remain unchanged.
- Choose green-up/red-down or red-up/green-down investment gain/loss colors.

## v3.10.0.5

- Expand permission-scoped MCP business tools for accounts/portfolios, assets,
  holdings, activities, spending, classifications, goals and planning; support
  editing existing access-token permissions. See
  [capability coverage](architecture/mcp-capability-coverage.md) for supported
  operations and exclusions.

## v3.10.0.4

- Disable upstream signed native-release workflows for fork tags; this does not
  establish a fork-native updater or signing identity.

## v3.10.0.3

- Localize frontend labels while preserving user-entered names and stored data.

## v3.10.0.2

- Allow explicit GHCR publishing from manual runs targeting a version tag;
  ordinary manual runs remain build/test-only.

## v3.10.0.1

- Add a configurable standard HTTP market-data service and exact asset lookup on
  the then-current upstream 3.10.0 development base. This integration is
  superseded by native providers in `v3.11.0.2`.
- Publish fork Docker images to GHCR only.

## Maintenance

Update this document with each release, using the actual tag-to-tag diff. Keep
pending work marked “Unreleased”; distinguish inherited upstream changes, new
functionality, fixes and migrations. Do not infer deployment availability or
successful validation from a tag or from the presence of tests.
