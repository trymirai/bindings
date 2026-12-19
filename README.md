# bindings

`#[bindings::export(..)]` turns a Rust API into Swift and Kotlin (UniFFI), TypeScript (napi), Python (PyO3) and browser (wasm-bindgen) bindings from one annotation.

## Add it to a crate

The dependency key must be `bindings`, because the generated code refers to `::bindings`. Add one feature per language you ship, with the same name as the `bindings` feature it enables, and depend on that language's crates directly. Their derive macros refer to themselves by absolute path, so `bindings` cannot re-export them.

```toml
[lib]
crate-type = ["lib", "cdylib", "staticlib"]

[features]
bindings-uniffi = ["bindings/bindings-uniffi", "dep:uniffi"]
bindings-napi = ["bindings/bindings-napi", "dep:napi", "dep:napi-derive", "dep:napi-build"]
bindings-pyo3 = ["bindings/bindings-pyo3", "dep:pyo3", "dep:pyo3-stub-gen", "dep:pyo3-build-config"]
bindings-wasm = ["bindings/bindings-wasm", "dep:wasm-bindgen"]

[dependencies]
bindings = { git = "https://github.com/trymirai/bindings", default-features = false }
uniffi = { version = "0.33", optional = true }
napi = { version = "3", optional = true }
napi-derive = { version = "3", optional = true }
pyo3 = { version = "0.30", features = ["extension-module"], optional = true }
pyo3-stub-gen = { version = "0.23", optional = true }
wasm-bindgen = { version = "0.2", optional = true }

[build-dependencies]
napi-build = { version = "2", optional = true }
pyo3-build-config = { version = "0.30", optional = true }
```

Exported `async` methods also need `tokio`, uniffi's `tokio` feature, `pyo3-async-runtimes` for PyO3 and `wasm-bindgen-futures` for wasm.

The crate root sets up UniFFI and the Python module:

```rust
#[cfg(feature = "bindings-uniffi")]
uniffi::setup_scaffolding!();

#[cfg(feature = "bindings-pyo3")]
#[pyo3::pymodule]
fn my_crate(module: &pyo3::Bound<'_, pyo3::types::PyModule>) -> pyo3::PyResult<()> {
    bindings::register_classes(module)
}
```

`build.rs`:

```rust
fn main() {
    #[cfg(feature = "bindings-napi")]
    napi_build::setup();
    #[cfg(feature = "bindings-pyo3")]
    pyo3_build_config::add_extension_module_link_args();
}
```

## Annotate the API

| Kind | On | Exposed as |
| --- | --- | --- |
| `Structure` / `Structure(Class)` | struct | plain record / class with field accessors |
| `Class` / `Class(Stream)` | struct | opaque handle / async iterator |
| `Enumeration` | enum | string enum or tagged union |
| `Error` / `Error(Flat)` | enum | thrown error with the `Display` message; `Flat` for variants that wrap non-exported types such as `io::Error` |
| `Alias` | type alias | alias in TypeScript |
| `Implementation` | impl block | its annotated methods |
| `Method(..)` | method in an `Implementation` | `Plain`, `Constructor`, `Factory`, `FactoryWithCallback`, `Getter`, `Setter`, `StreamNext` |

A public field of a `Structure` takes a Python constructor default with `#[bindings::export(default = <expr>)]`.

Every method in an exported `impl` needs a `Method` annotation. PyO3 classes are passed by value, so exported classes implement `Clone`; keep shared state in an `Arc`. Synchronous Python calls to `Plain` methods without `&mut self`, `Constructor` and `Factory` methods release the GIL, so their arguments and results are `Send`.
