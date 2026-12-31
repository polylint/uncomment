<!--
AI-RULEZ :: GENERATED FILE — DO NOT EDIT
Content-Hash: blake3:1efb2c995029b335019f19ef3c079c119343663da6bd89eb5b3ab9424339129d
Source-Hash: blake3:ee7ac16b7a12429895c2d634be73d2b1cfc5ff9573435d3f31d627af1aa0c74a
Schema-Version: v1
-->

# Rust Library Integration

```toml
[dependencies]
uncomment = "3.13"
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
The grammars of the built-in languages are compiled into the binary; any other language
downloads its grammar on first use. No custom MCP server is part of this library API.
