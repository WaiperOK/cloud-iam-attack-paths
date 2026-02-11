# cloud-iam-attack-paths

Graph-style IAM attack path evaluator for cloud privilege escalation chains.

## What it does

Evaluates IAM signals and emits deterministic risk findings for path prioritization.

## Architecture

```mermaid
flowchart LR
  Input["Input Stream"] --> Core["Risk Engine"]
  Core --> CLI["CLI Runtime"]
  Core --> Findings["Findings"]
```

## Quickstart

```bash
cargo test
cargo run -- "public admin token leaked"
```
