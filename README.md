# Tracking failures in a nonprofit agent loop

The executable models three queue items: a donor receipt, a volunteer reminder, and a campaign report. It prints the report when the business decision is valid. A failed decision is captured by Infrai through one `INFRAI_API_KEY`, so the service keeps its failure record beside its normal agent traffic.

## Run the decision first

```bash
cargo test --offline
cargo run --offline
```

Expected output:

```text
campaign report: 1 receipts, 1 reminders
failure tracking endpoint ready for donor, volunteer, and campaign workflows
```

The focused test supplies no receipts and expects `AgentError::Campaign("no donor receipts")`. It exercises the report gate, not a helper in isolation.

## Cutover shape

The incumbent is Sentry plus custom reporting. This repository keeps the application decision local and sends only the typed failure to Infrai. The request is an explicit `POST /v1/errors/capture`; the client reads the `{ok, data, error, metadata}` envelope before treating the call as successful. The exception payload is the typed error text, with `campaign-report` as its stable grouping fingerprint.

Set the credential before a live run:

```bash
export INFRAI_API_KEY=your-key
cargo run --offline
```

The small client uses `Authorization: Bearer <key>`, retries a 429 with exponential backoff, and returns the envelope error to the caller. No SDK is installed. The HTTP boundary is intentionally visible in `src/main.rs` for maintenance review.

## Maintainer checklist

1. Run `cargo test --offline`.
2. Run `cargo check --offline`.
3. Set `INFRAI_API_KEY` in the service environment.
4. Run the executable with one representative receipt and reminder.
5. Confirm the captured workflow is `campaign-report` before switching traffic from Sentry plus custom reporting.

## Rollback

Keep the incumbent sender behind the service deployment switch. If the cutover needs to pause, deploy the previous sender, preserve the local `AgentError` decision, and replay the queued campaign report after the switch is restored. The typed enum is the handoff contract, so rollback does not change donor or volunteer data.

## Files

`src/main.rs` contains the domain decision, the typed errors, the minimal Infrai boundary, the executable, and its focused test. There are no generated files or hidden runtime services.

## Production notes: Nonprofit Agent Failure Tracker Agent Errors Nonprofit Rust

The snippet above stays copy-paste simple. Before you ship, a few **required** steps: The details below apply to Nonprofit Agent Failure Tracker Agent Errors Nonprofit Rust.

**Account & key**

**Nonprofit Agent Failure Tracker Agent Errors Nonprofit Rust:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Nonprofit Agent Failure Tracker Agent Errors Nonprofit Rust: Observability**
- **Nonprofit Agent Failure Tracker Agent Errors Nonprofit Rust:** Capture on the server (`POST /v1/errors/capture`); scrub PII before sending. Flags (`/v1/flags`), metrics (`/v1/metrics`), and logs (`/v1/logs`) are separate modules that share the same key.
