# LedgerRail File Guide

This guide is for students who want to catch up quickly.

If you just cloned the repo, do not start by reading every file line by line in random order. Read with a map. This document gives you that map.

This guide supports the whole series, not only the timeout lesson. Timeout is just the first topic we study in depth. The same files will keep becoming important again when we move into retries, idempotency, duplicate execution, callback reliability, reconciliation, observability, and durable execution thinking.

## Best Reading Order

If you want the fastest path to understanding the current system, read the files in this order:

1. [../src/main.rs](../src/main.rs)
2. [../src/api.rs](../src/api.rs)
3. [../src/model.rs](../src/model.rs)
4. [../src/db.rs](../src/db.rs)
5. [../src/queue.rs](../src/queue.rs)
6. [../src/worker.rs](../src/worker.rs)
7. [../src/provider.rs](../src/provider.rs)
8. [../src/callback.rs](../src/callback.rs)
9. [../src/observability.rs](../src/observability.rs)
10. [../src/reconcile.rs](../src/reconcile.rs)
11. [../src/config.rs](../src/config.rs)

That order helps because it follows the main execution story instead of the alphabetical file list.

## System Story In One Pass

Here is the current flow from request to outcome:

```text
main.rs
  -> starts the server, database, queue, and worker

api.rs
  -> accepts POST /payments
  -> creates a payment row
  -> creates a job in the queue

worker.rs
  -> polls the queue
  -> loads the payment
  -> calls the provider
  -> updates payment status
  -> marks the job done or requeues it
  -> sends callback log behavior

provider.rs
  -> simulates success, failure, or timeout based on the payment reference
```

If you can retell that story in your own words, you already understand the skeleton of the repo.

## How This Repo Connects To The Whole Series

We are using one evolving system to study many reliability topics.

Here is the broader map:

- timeout:
  how the system behaves when waiting stops before truth is known
- retry design:
  who should retry, when, and under what safety conditions
- idempotency:
  how to prevent duplicate business intent from creating duplicate harm
- duplicate execution:
  what happens when the same work is replayed from different layers
- partial success:
  what happens when one step succeeds and another step fails
- callback reliability:
  how downstream notification can succeed, fail, or be delayed
- reconciliation:
  how later evidence can correct or confirm local belief
- observability:
  how operators learn what really happened
- durable execution:
  how local state supports safe continuation after crashes, delays, or ambiguity

The current codebase is still weak, which is exactly why it is useful for this series.

## File-By-File Guide

### `src/main.rs`

This is the application entry point.

What it currently does:

- creates the `data` directory if it does not exist
- opens the SQLite database through `Database::new(...)`
- initializes the schema with `db.init()`
- creates the queue wrapper
- creates shared application state for the API
- creates the worker with the database, queue, provider, and callback client
- starts the worker in the background with `tokio::spawn(...)`
- binds the HTTP server to `127.0.0.1:8080`

Why it matters:

This file shows the top-level composition of the system. If you want to know what pieces exist and how they are wired together, start here.

Current teaching note:

`main.rs` is where future lessons will become visible at the top level. As the series grows, this file is likely to reveal new background components, stronger wiring, and more explicit execution responsibilities.

### `src/api.rs`

This file owns the HTTP layer.

What it currently does:

- exposes `POST /payments`
- exposes `GET /payments/:id`
- logs when a request is received
- generates a new `payment_id`
- generates a new `job_id`
- inserts the payment into the database
- enqueues background work
- returns the created IDs to the caller
- fetches stored payment records on GET

Why it matters:

This is the boundary where client intent becomes local state plus queued work.

Current teaching note:

The API is intentionally simple. It is not doing advanced validation, idempotency checks, authentication, or request deduplication yet. That makes it important later when we study ingress safety and idempotent boundaries.

### `src/model.rs`

This file defines the current domain types.

What it currently contains:

- `CreatePaymentRequest`
- `Payment`
- `PaymentStatus`
- `ProviderSuccess`

Why it matters:

This file tells you the vocabulary of the system. If you want to know what a payment looks like, what fields exist, and how status is represented, read this file.

Current teaching note:

The current `PaymentStatus` model is intentionally shallow:

- `Pending`
- `Processing`
- `Succeeded`
- `Failed`

That is one of the core weaknesses in the starter system because it does not model ambiguity explicitly.

This file will also matter later when we talk about richer execution states such as ambiguous outcomes, retry scheduling, terminal failure, and reconciliation-driven correction.

### `src/db.rs`

This file owns SQLite persistence.

What it currently does:

- opens a SQLite connection on demand
- creates the `payments` table
- creates the `job_queue` table
- inserts new payment rows
- updates payment status
- fetches payment records
- inserts queued jobs
- fetches the next queued job
- marks jobs as done
- requeues jobs

Why it matters:

This file is where the system turns runtime actions into durable local records.

Current teaching note:

The queue is stored in SQLite as a simple table. That keeps the project easy to run, but it is still a weak queue design. There is no lease timeout, no worker heartbeat, and no ownership recovery logic yet. That makes this file important later when we study queue safety, retries, and durable work ownership.

### `src/queue.rs`

This file is a very thin wrapper around queue-related database operations.

What it currently does:

- enqueues a job
- fetches the next job
- marks a job done
- requeues a job

Why it matters:

It gives queue behavior a separate interface so the worker does not talk directly to every queue SQL call.

Current teaching note:

This queue layer is intentionally simple. It does not yet behave like a mature durable work queue. Later lessons on retry control, redelivery, and worker ownership will put more design pressure here.

### `src/worker.rs`

This is the most important file in the execution core, and it becomes central in several lessons.

What it currently does:

- runs forever in a loop
- polls the queue at a fixed interval
- picks the next queued job
- logs the picked job and attempt count
- marks the payment as `processing`
- loads the payment record
- calls the provider with a timeout budget
- handles success, provider failure, and timeout differently

Current behavior on each outcome:

- success:
  updates payment to `succeeded`, marks the job done, loads the updated payment, logs callback delivery behavior
- provider error:
  updates payment to `failed`, marks the job done
- timeout:
  logs timeout, updates payment to `failed`, requeues the job immediately

Why it matters:

This file is the center of execution behavior. If you want to understand how the system currently decides what to do after work starts, study this file carefully.

Current teaching note:

The timeout branch is intentionally weak. The worker does not yet model ambiguous truth honestly. It times out locally, marks the payment as failed, and requeues quickly, even though the provider may still have acted.

This same file will matter later for:

- timeout classification
- retry ownership
- duplicate execution risk
- partial success handling
- callback sequencing
- durable step design

### `src/provider.rs`

This file simulates the external payment provider.

What it currently does:

- if the payment reference contains `"timeout"`, it sleeps for 5 seconds and returns an error after the worker's wait budget has already expired
- if the payment reference contains `"fail"`, it returns an immediate provider rejection
- otherwise it sleeps briefly and returns success with a fake `provider_ref`

Why it matters:

This is how the repo creates predictable lab scenarios without needing a real third-party provider.

Current teaching note:

This file is where timeout and failure are deliberately made easy to trigger for classroom use. Later, this file also becomes useful for talking about adapter boundaries, provider semantics, and which failures are safe to retry.

### `src/callback.rs`

This file simulates downstream merchant notification behavior.

What it currently does:

- if the payment has a `callback_url`, it logs `callback_delivered`
- if the payment has no `callback_url`, it logs `callback_skipped`

Why it matters:

It preserves the shape of a multi-step execution workflow: provider step first, downstream notification step after.

Current teaching note:

This is not real HTTP callback delivery yet. It is intentionally lightweight so students can understand the flow before we add more realism. Later lessons on partial success and callback reliability will make this file much more important.

### `src/observability.rs`

This file owns the current logging helper.

What it currently does:

- prints log lines in a consistent format

Why it matters:

Even though the observability is still basic, it gives us a readable execution story in the terminal.

Current teaching note:

The logging is intentionally simple right now. We will later have good reasons to discuss stronger observability, correlation IDs, structured evidence, and what operators need in order to tell truth from assumption.

### `src/reconcile.rs`

This file is currently a placeholder.

What it currently does:

- defines a `Reconciler` type
- exposes a `tick()` method
- does nothing meaningful yet

Why it matters:

This file exists because later lessons need a place where uncertain or ambiguous outcomes can be revisited using later evidence.

Current teaching note:

For the timeout chapter, this file is important precisely because it is empty. Its emptiness tells you the current weak system has no real evidence-gathering path after uncertainty appears.

Later in the series, this file will matter not only for timeout ambiguity, but also for callback healing, provider truth checks, and cases where local belief must be compared to later external evidence.

### `src/config.rs`

This file stores shared runtime constants.

What it currently contains:

- `APP_HOST`
- `DB_PATH`
- `WORKER_POLL_MS`
- `PROVIDER_TIMEOUT_MS`

Why it matters:

This file keeps important timing and runtime values in one obvious place.

Current teaching note:

The `PROVIDER_TIMEOUT_MS` value is directly relevant to the opening lesson because it defines the local wait budget that the fake provider can exceed. More broadly, `config.rs` matters whenever we discuss operational tuning, polling, retry timing, and budget choices.

### `data/ledger_rail.db`

This is the local SQLite database file.

What it currently contains:

- persisted payment rows
- persisted queue rows

Why it matters:

It lets you inspect what the system believes locally, even after requests finish.

Current teaching note:

If the repo was previously run before you cloned it, this file may already contain old records. That is normal for a classroom starter repo, but be aware of it when inspecting data.

## Which Files Matter Most By Topic

### Timeout

If you only have a few minutes before class or need to catch up fast, prioritize these:

1. [../src/worker.rs](../src/worker.rs)
2. [../src/provider.rs](../src/provider.rs)
3. [../src/model.rs](../src/model.rs)
4. [../src/reconcile.rs](../src/reconcile.rs)
5. [../src/db.rs](../src/db.rs)
6. [../src/config.rs](../src/config.rs)

Why these files:

- `worker.rs` shows the current timeout decision
- `provider.rs` shows how the timeout is triggered
- `model.rs` shows the current weak state vocabulary
- `reconcile.rs` shows what is missing
- `db.rs` shows what truth is stored locally
- `config.rs` shows the timeout budget

### Retry Design

Prioritize:

1. [../src/worker.rs](../src/worker.rs)
2. [../src/queue.rs](../src/queue.rs)
3. [../src/db.rs](../src/db.rs)
4. [../src/config.rs](../src/config.rs)
5. [../src/provider.rs](../src/provider.rs)

Why:

- the worker currently decides retry behavior
- the queue and database show how work is re-entered
- config values influence poll and timeout behavior
- the provider side helps us distinguish retryable and non-retryable outcomes

### Idempotency And Duplicate Execution

Prioritize:

1. [../src/api.rs](../src/api.rs)
2. [../src/model.rs](../src/model.rs)
3. [../src/db.rs](../src/db.rs)
4. [../src/worker.rs](../src/worker.rs)

Why:

- the API is where ingress identity and duplicate intent start to matter
- the model shows what business identity exists today and what is missing
- the database reveals what durable uniqueness the system does or does not enforce
- the worker shows where replay can create duplicate harm

### Callback Reliability And Partial Success

Prioritize:

1. [../src/callback.rs](../src/callback.rs)
2. [../src/worker.rs](../src/worker.rs)
3. [../src/model.rs](../src/model.rs)
4. [../src/db.rs](../src/db.rs)

Why:

- callback delivery is currently simulated and non-durable
- the worker controls the ordering between provider success and callback behavior
- the model and database show how little step-level truth is currently persisted

### Reconciliation

Prioritize:

1. [../src/reconcile.rs](../src/reconcile.rs)
2. [../src/worker.rs](../src/worker.rs)
3. [../src/provider.rs](../src/provider.rs)
4. [../src/db.rs](../src/db.rs)

Why:

- reconciliation is the missing answer to uncertainty in the starter system
- the worker is where uncertainty first appears
- the provider is the source of later evidence in many scenarios
- the database is where local belief must be compared and updated

### Observability

Prioritize:

1. [../src/observability.rs](../src/observability.rs)
2. [../src/worker.rs](../src/worker.rs)
3. [../src/api.rs](../src/api.rs)
4. [../src/callback.rs](../src/callback.rs)

Why:

- observability is created partly by the logging helper and partly by what the execution path chooses to emit
- these files together show the current execution story operators can and cannot see

## Current Weak Spots Students Should Be Able To Name

After reading the current code, you should be able to say out loud that the system is weak in at least these ways:

- timeout is treated too much like generic failure
- ambiguity is not stored as a first-class state
- the worker requeues too aggressively after timeout
- retry ownership is still naive
- idempotency is not designed yet
- the reconciliation path is not implemented yet
- callback delivery is simulated, not durable
- observability is present but still very basic
- queue ownership and recovery semantics are weak

If you can name those weak spots clearly, you are ready for the lesson.

## Fast Self-Check

Before moving on, make sure you can answer these:

1. Which file starts the server and worker?
2. Which file inserts new payment rows?
3. Which file simulates timeout behavior?
4. Which file decides what to do after provider success, failure, or timeout?
5. Which file is supposed to become important later for uncertainty resolution?

If you can answer those without guessing, you are caught up enough to follow the teaching session well.

If you want to go one level deeper, ask yourself these too:

1. Which file would likely change first when we add idempotency?
2. Which file currently owns retry decisions?
3. Which file is missing the step-level truth needed for partial success analysis?
4. Which file would operators depend on first during an incident?
