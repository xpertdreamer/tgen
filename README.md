# tgen

Template generator compatible with pgen

## Core idea:

A template generator compatible with pgen built as a hybrid C + Rust + GTK4 desktop utility. Instead of writing raw JSON by hand, the user describes a project layout in a concise, human-readable DSL inside a live editor, seeing the resulting pgen-compatible JSON template and diagnostics update in real time.

The application separates low-level parsing, safe serialization, and graphical presentation across three layers:

* C (DSL Compiler Engine): Implements a zero-copy lexer and recursive-descent parser backed by a custom arena allocator. It parses DSL directives, normalizes paths and multiline indentation, substitutes {{name}} placeholders, and returns flat node arrays or exact byte-offset error coordinates without per-node heap allocations.
* Rust (Core Bridge & Serialization): Manages the lifetime of the C arena safely via RAII (Drop), borrows processed strings as zero-copy &str views, maps C error offsets into human-readable diagnostics, and serializes the resulting structure into formatted JSON (serde_json).
* GTK4 (gtk4-rs UI): Provides a native desktop interface with a split-pane code editor (GtkSourceView), real-time JSON preview, inline syntax error highlighting based on C parser offsets, and file export controls.
