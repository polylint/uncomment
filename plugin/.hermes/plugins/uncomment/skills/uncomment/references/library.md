<!--
AI-RULEZ :: GENERATED FILE — DO NOT EDIT
Content-Hash: blake3:a9553c6e377d77bcfe912080c9ab0eba7900a70c2f7eeb4243cbbef79b2a5aa5
Source-Hash: blake3:456fb9265531fafc532aa584b70eed59d0720473da2d8f4ab879a2bfc92f6d85
Schema-Version: v1
-->

# Rust Library Integration

```toml
[dependencies]
uncomment = "3.10"
anyhow = "1"
```

`Processor` and `ConfigManager` expose the same AST-based processing used by the
CLI. `process_file_with_config` reads the source and returns a `ProcessedFile`; it
does not write the processed bytes back.

```rust
use std::path::Path;
use uncomment::{Processor, config::ConfigManager};

fn preview() -> anyhow::Result<()> {
    let manager = ConfigManager::new(Path::new("."))?;
    let mut processor = Processor::new_with_config(&manager);
    let result = processor.process_file_with_config(Path::new("src/lib.rs"), &manager, None)?;
    println!("{}", result.processed_content);
    Ok(())
}
```

Use `Processor::inspect` for individual comment records and preservation reasons,
or `Processor::plan_removals` for the removable ones. Both accept source text, a path
and a `ResolvedConfig`. Preserve byte offsets; they are not character indices.

Pass the removals to `Processor::removal_edits` to get the edits that apply them. Do not
delete the ranges yourself: where a comment is all that separates two tokens
(`int/* c */x`), the edit writes a space.

The CLI's `scan`, `keep`, `lint` and removal planner share this inspection surface,
so use it rather than implementing another comment detector with text matching.
The language pack is compiled into the binary; no runtime grammar download or
custom MCP server is part of this library API.
