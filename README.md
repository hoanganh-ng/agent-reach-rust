# Agent Reach Rust

A standalone Rust port of [Agent Reach](https://github.com/Panniantong/agent-reach). The first milestone implements the channel catalog. Search, reads, and login are planned.

```sh
cargo run --release -- channels
cargo test
```

`channels` lists the eight approved platforms and their catalog metadata in the upstream JSON format. The binary runs without Python. The catalog includes action metadata for later milestones.

See [project decisions](DECISIONS.md) for the approved scope.
