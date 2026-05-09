# dbt-impact

A fast CLI tool to explore **upstream** and **downstream** model dependencies from a dbt `manifest.json`.

Built with Rust.

---

## Motivation

When you're about to change a dbt model, you want to quickly answer:

> "What will break if I change this model?"

`dbt-impact` reads your project's `manifest.json` and traverses the dependency graph so you don't have to trace the DAG manually.

---

## Installation

### Build from source

Requires Rust 1.85+ (Edition 2024).

```bash
git clone https://github.com/cafenoctua/dbt-impact
cd dbt-impact
cargo build --release
# binary: ./target/release/dbt-impact
```

### Add to PATH (optional)

```bash
cp ./target/release/dbt-impact ~/.local/bin/
```

---

## Usage

```bash
# Find all downstream models that depend on stg_orders
dbt-impact downstream stg_orders

# Find all upstream dependencies of mart_revenue
dbt-impact upstream mart_revenue

# Limit traversal depth
dbt-impact downstream stg_orders --depth 2

# Use a specific manifest.json path
dbt-impact downstream stg_orders --manifest ./target/manifest.json

# Output formats: list (default), tree, json
dbt-impact downstream stg_orders --format tree
dbt-impact downstream stg_orders --format json
```

### Output examples

**list (default)**

```
model.jaffle_shop.stg_orders
model.jaffle_shop.fct_orders
model.jaffle_shop.mart_revenue
```

**tree**

```
model.jaffle_shop.stg_orders
└── model.jaffle_shop.fct_orders
    └── model.jaffle_shop.mart_revenue
```

**json**

```json
[
  "model.jaffle_shop.stg_orders",
  "model.jaffle_shop.fct_orders",
  "model.jaffle_shop.mart_revenue"
]
```

---

## Options

| Option | Default | Description |
|--------|---------|-------------|
| `--manifest <PATH>` | `manifest.json` | Path to dbt manifest.json |
| `--depth <N>` | unlimited | Maximum traversal depth |
| `--format <FORMAT>` | `list` | Output format: `list`, `tree`, or `json` |

---

## How it works

dbt generates a `manifest.json` file in the `target/` directory after each `dbt compile` or `dbt run`. This file contains `child_map` and `parent_map` entries that encode the full dependency graph.

`dbt-impact` deserializes this file and runs a **breadth-first search (BFS)** starting from the specified model, optionally bounded by `--depth`.

---

## Development

```bash
# Run all tests
cargo test

# Run unit tests only
cargo test --lib

# Run integration tests only
cargo test --test integration_test
```

Integration tests use a small fixture manifest at `tests/fixtures/manifest.json` based on the [jaffle_shop](https://github.com/dbt-labs/jaffle_shop) sample project.

---

## License

[MIT](./LICENSE)

---

## 日本語

dbtの `manifest.json` から上流・下流のモデル依存関係をたどるCLIツールです。

### インストール

```bash
git clone https://github.com/cafenoctua/dbt-impact
cd dbt-impact
cargo build --release
```

### 使い方

```bash
# stg_orders の下流（影響を受けるモデル）を探索
dbt-impact downstream stg_orders

# mart_revenue の上流（依存しているモデル）を探索
dbt-impact upstream mart_revenue

# 探索深さを2に制限
dbt-impact downstream stg_orders --depth 2

# manifest.jsonのパスを指定（デフォルト: ./manifest.json）
dbt-impact downstream stg_orders --manifest ./target/manifest.json

# 出力形式を選択: list（デフォルト）/ tree / json
dbt-impact downstream stg_orders --format tree
```

dbtプロジェクトで `dbt compile` または `dbt run` を実行すると `target/manifest.json` が生成されます。このファイルを `--manifest` オプションで指定してください。
