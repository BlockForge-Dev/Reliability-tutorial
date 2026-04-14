# LedgerRail

If you cloned this repository for my class, you are in the right place.

I am using this repo to teach reliability engineering through a small Rust system. I am not using it mainly to teach Rust from zero. Rust is the vehicle. The real lesson is how execution systems behave when the world becomes messy, uncertain, slow, duplicated, delayed, or misleading.

This repo starts weak on purpose. I want you to see the weak version first, run it yourself, observe what it does, and then improve it one reliability topic at a time.

## What I Want You To Learn From This Repo

As you work through this project, I want you to get better at:

- thinking about execution systems differently from normal CRUD apps
- separating known failure from unknown truth
- asking the right operator questions before writing code
- observing system behavior through logs and persisted state
- improving a weak system step by step instead of hiding behind polished architecture diagrams

For our opening chapter, the most important idea is simple:

A timeout does not automatically mean the external action failed.

Sometimes it only means we stopped waiting before we had enough evidence.

But this series is bigger than timeout. Over the full journey, we will use this same repo to study:

- timeout and ambiguous truth
- retry design and retry storms
- idempotency and duplicate execution
- partial success across multi-step workflows
- callback delivery reliability
- reconciliation and later evidence gathering
- observability and operator visibility
- queue ownership, work recovery, and durable execution thinking

## What This Repo Simulates

LedgerRail is a tiny payment execution study system.

At a high level, it does this:

```text
Client
  -> POST /payments
  -> API stores the payment in SQLite
  -> API enqueues background work
  -> Worker picks the job
  -> Worker calls a fake provider
  -> Worker updates local state
  -> Worker logs callback delivery or skip behavior
```

This repo is intentionally small enough to read in one sitting, but realistic enough to expose reliability problems that matter in real systems.

## What The Full Series Is About

This repository is the home base for the whole series, not just the timeout lesson.

We will keep returning to the same system and hardening it from different angles so you can see how reliability thinking compounds over time.

That means this repo is designed to support lessons like:

- why execution systems are different from normal CRUD applications
- how to classify failures instead of flattening them into generic errors
- why retry is not always the right first response
- how duplicate requests and duplicate side effects happen
- why idempotency belongs at carefully chosen boundaries
- how callbacks can succeed, fail, or arrive late
- why reconciliation exists in serious payment and ledger systems
- how weak observability hides the truth from operators
- why durable local state matters when processes crash or time out

Timeout is our first stop, not the whole map.

## What This Repo Is Not

This repo is not:

- a production-grade payment engine
- a full Rust curriculum
- a final architecture to copy blindly
- a system that already models uncertainty correctly

Its weaknesses are part of the lesson.

## The Five Questions I Want You To Keep Asking

When you run any scenario in this repo, keep coming back to these five questions:

1. What failed?
2. Where did it fail?
3. Is truth known or unknown?
4. What can be retried safely?
5. What must be reconciled later?

If you learn to ask those questions consistently, you are already thinking beyond beginner-level backend development.

## Start Here

Read these docs in this order:

1. This README for the class framing and run commands.
2. [docs/FILE_GUIDE.md](docs/FILE_GUIDE.md) for a fast catch-up on what each file currently does.
3. The source files for the specific lesson we are working on.

For the current timeout lesson, focus especially on:

- [src/worker.rs](src/worker.rs)
- [src/provider.rs](src/provider.rs)
- [src/reconcile.rs](src/reconcile.rs)
- [src/db.rs](src/db.rs)
- [src/model.rs](src/model.rs)

## Prerequisites

Before you run the project, make sure you have:

- Rust installed through `rustup`
- Git installed
- a terminal
- optional: a SQLite viewer if you want to inspect the local database directly

This repo uses SQLite locally, so you do not need Docker, Postgres, Redis, or external cloud setup just to begin.

## Run The Project

From the root of the repo:

```bash
cargo check
cargo run
```

The application starts on `127.0.0.1:8080`.

When the server starts, it also starts the background worker automatically.

You may see warnings about `Reconciler` being unused. That is expected in this starter version because reconciliation is part of the wider series, not a finished subsystem yet.

## See The Happy Path

Keep `cargo run` running in one terminal.

Open a second terminal and create a payment.

### PowerShell Commands

If you are on Windows, this is the easiest path because PowerShell will parse the JSON for you:

```powershell
$response = Invoke-RestMethod `
  -Method Post `
  -Uri "http://127.0.0.1:8080/payments" `
  -ContentType "application/json" `
  -Body '{"merchant_id":"m_123","amount":5000,"currency":"NGN","reference":"demo-001","callback_url":"http://merchant.local/callback"}'

$response

Invoke-RestMethod `
  -Method Get `
  -Uri "http://127.0.0.1:8080/payments/$($response.payment_id)"
```

### `curl` Alternative

If you prefer `curl`, use:

```bash
curl -X POST http://127.0.0.1:8080/payments \
  -H "content-type: application/json" \
  -d '{
    "merchant_id":"m_123",
    "amount":5000,
    "currency":"NGN",
    "reference":"demo-001",
    "callback_url":"http://merchant.local/callback"
  }'
```

Then query the payment with the returned `payment_id`:

```bash
curl http://127.0.0.1:8080/payments/<payment_id>
```

## What You Should See On The Happy Path

On the happy path, this weak system should still look clean and understandable.

You should see a flow like this in the server logs:

```text
[api] request_received ...
[db] payment_created ...
[queue] job_enqueued ...
[worker] job_picked ...
[provider] charge_started ...
[provider] charge_succeeded ...
[callback] callback_delivered ... or callback_skipped ...
```

You should also see the payment move into a `succeeded` state when you query it.

One important note:

The callback client in this starter repo does not make a real outbound HTTP request yet. It simulates downstream delivery by logging whether a callback would be delivered or skipped. I still want that shape in the system because later lessons will make callback reliability, partial success, and downstream delivery more realistic.

## Why I Want You To Start With The Happy Path

Before we study failure, I want you to see the normal execution flow clearly.

If you cannot describe the healthy path, you will struggle to reason about the broken path.

When you run the happy path, pay attention to:

- which module accepts the request
- where the payment is stored
- where background work is scheduled
- which module calls the provider
- where the final status is written

That will make every later lesson easier to follow, especially timeout, retries, and idempotency.

## After The Happy Path, Trigger A Timeout

Once you have seen the normal flow, trigger the weakness we will study first:

### PowerShell

```powershell
$timeoutResponse = Invoke-RestMethod `
  -Method Post `
  -Uri "http://127.0.0.1:8080/payments" `
  -ContentType "application/json" `
  -Body '{"merchant_id":"m_123","amount":5000,"currency":"NGN","reference":"demo-timeout-001","callback_url":"http://merchant.local/callback"}'

$timeoutResponse
```

### `curl`

```bash
curl -X POST http://127.0.0.1:8080/payments \
  -H "content-type: application/json" \
  -d '{
    "merchant_id":"m_123",
    "amount":5000,
    "currency":"NGN",
    "reference":"demo-timeout-001",
    "callback_url":"http://merchant.local/callback"
  }'
```

This request times out because:

- [src/provider.rs](src/provider.rs) sleeps for 5 seconds when the reference contains `"timeout"`
- [src/config.rs](src/config.rs) sets the provider timeout budget to `2000` milliseconds
- [src/worker.rs](src/worker.rs) stops waiting after that budget expires

## What I Want You To Notice In The Timeout Case

The system times out locally, but that does not prove the provider did nothing.

That means the real problem is not just slowness. The real problem is uncertainty.

I want you to notice the gap between:

- what the system actually knows
- what the system assumes
- what the system does next

That gap is where reliability engineering starts to matter.

## Why Timeout Is Our First Topic

Timeout is the best first lesson because beginners often collapse it into a simple error case.

But in execution systems, timeout can mean:

- the provider never received the request
- the provider received it and is still working
- the provider already completed the side effect
- the provider rejected it after we stopped waiting

If we blindly retry while truth is still unknown, we can create duplicate harm.

That is why I want you to study timeout first before retries, idempotency, reconciliation, or callback reliability in full detail.

## What Is Intentionally Weak Right Now

The current starter version includes weaknesses that we will improve later:

- status modeling is shallow
- timeout ambiguity is not modeled honestly enough
- the worker requeues too aggressively after timeout
- retry ownership is still naive
- there is no real reconciliation loop yet
- duplicate prevention is not designed yet
- observability is still very basic
- idempotency is not yet part of the design
- callback delivery is simulated rather than durable
- queue ownership and recovery semantics are still weak

Do not panic when you see those weaknesses. I put them there so we have something real to reason about and improve.

## How To Catch Up Quickly

If you joined the lesson late or want to orient yourself faster:

1. Run the happy path.
2. Read [docs/FILE_GUIDE.md](docs/FILE_GUIDE.md).
3. Trace the request across `api -> db -> queue -> worker -> provider -> db -> callback`.
4. Then open the files for the current lesson topic.

That is the fastest way to stop feeling lost.

## How This Repo Will Grow Across The Series

As the series continues, do not think of each topic as a disconnected mini-project.

We will keep using this same repo to ask stronger questions and make stronger design choices. A change we make for timeout will later affect how we think about retries. A change we make for retries will later affect idempotency. A change we make for idempotency will later affect reconciliation, callbacks, and operational truth.

That is the point of teaching from one evolving codebase:

- you see why each new concept is needed
- you see how one weakness puts pressure on another part of the design
- you learn to reason about systems, not isolated tricks

## Current File Layout

- [src/main.rs](src/main.rs)
- [src/api.rs](src/api.rs)
- [src/model.rs](src/model.rs)
- [src/db.rs](src/db.rs)
- [src/queue.rs](src/queue.rs)
- [src/worker.rs](src/worker.rs)
- [src/provider.rs](src/provider.rs)
- [src/callback.rs](src/callback.rs)
- [src/observability.rs](src/observability.rs)
- [src/reconcile.rs](src/reconcile.rs)
- [src/config.rs](src/config.rs)
- [data/ledger_rail.db](data/ledger_rail.db)

The separate file guide explains what each of these currently does.

## Working Agreement For This Class

As you use this repo, I want you to resist a few common habits:

- do not call every failure an "error" and stop there
- do not assume timeout means business failure
- do not jump to retries before asking whether retries are safe
- do not assume idempotency is something you sprinkle in later without design pressure
- do not think reconciliation is optional in systems that can lose certainty
- do not treat local database state as the whole truth
- do not focus only on code syntax and miss the system behavior

The goal is not just to make the code compile.

The goal is to think clearly under uncertainty.

## Final Note

If this repo feels a little incomplete, that is intentional.

I want you to see the weak system before the hardened system. That contrast is where the learning happens.
