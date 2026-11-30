# Agent Reach Rust port decisions

## ADR-001 — Supported channels

Accepted on 2026-11-30. The port covers Web, GitHub, YouTube, Reddit, X (`twitter`), LinkedIn, Facebook, and Instagram. It preserves the existing commands and JSON response format for supported channels.

Bilibili, Xiaohongshu, V2EX, Xueqiu, BOSS, and Xiaoyuzhou are outside the port scope.

## ADR-002 — Standalone Rust repository

Accepted on 2026-11-30. The public repository contains Rust implementation and tests, Cargo manifests, fixtures, and documentation. The executable has no Python fallback. The upstream checkout stays separate as the reference for Rust Anything compatibility checks.

The initial compatibility baseline is upstream commit [`8d9ecc1`](https://github.com/Panniantong/agent-reach/commit/8d9ecc1).
