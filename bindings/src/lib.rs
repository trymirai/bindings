#[cfg(feature = "bindings-pyo3")]
pub use inventory;
pub use mirai_bindings_macros::export;

#[cfg(feature = "bindings-pyo3")]
pub struct PyClassRegistration {
    pub register: fn(&::pyo3::Bound<'_, ::pyo3::types::PyModule>) -> ::pyo3::PyResult<()>,
}

#[cfg(feature = "bindings-pyo3")]
::inventory::collect!(PyClassRegistration);

#[cfg(feature = "bindings-pyo3")]
pub fn register_classes(module: &::pyo3::Bound<'_, ::pyo3::types::PyModule>) -> ::pyo3::PyResult<()> {
    ::inventory::iter::<PyClassRegistration>().try_for_each(|registration| (registration.register)(module))
}

#[cfg(feature = "bindings-napi")]
pub mod napi;

#[cfg(feature = "bindings-wasm")]
pub use js_sys;

#[cfg(feature = "bindings-wasm")]
pub mod wasm;

#[macro_export]
macro_rules! setup {
    () => {
        #[cfg(feature = "bindings-uniffi")]
        ::uniffi::setup_scaffolding!();
        #[cfg(feature = "bindings-uniffi")]
        const _: () = $crate::same_version::<::uniffi::RustBuffer>();
        #[cfg(feature = "bindings-napi")]
        const _: () = $crate::same_version::<::napi::Env>();
        #[cfg(feature = "bindings-pyo3")]
        const _: () = $crate::same_version::<::pyo3_stub_gen::type_info::PyClassInfo>();
        #[cfg(feature = "bindings-wasm")]
        const _: () = $crate::same_version::<::wasm_bindgen::JsValue>();
    };
    ($module:ident) => {
        $crate::setup!();

        #[cfg(feature = "bindings-pyo3")]
        #[::pyo3::pymodule]
        fn $module(module: &::pyo3::Bound<'_, ::pyo3::types::PyModule>) -> ::pyo3::PyResult<()> {
            $crate::register_classes(module)
        }
    };
    ($module:ident, $init:path) => {
        $crate::setup!();

        #[cfg(feature = "bindings-pyo3")]
        #[::pyo3::pymodule]
        fn $module(module: &::pyo3::Bound<'_, ::pyo3::types::PyModule>) -> ::pyo3::PyResult<()> {
            $crate::register_classes(module)?;
            $init(module)
        }
    };
}

#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "`{Self}` comes from a different version of its crate than the one mirai-bindings is built with",
    label = "depend on the version listed in mirai-bindings' Cargo.toml",
    note = "the check uses `RustBuffer` for uniffi, `Env` for napi, `PyClassInfo` for pyo3-stub-gen and `JsValue` for wasm-bindgen"
)]
pub trait SameVersion {}

#[cfg(feature = "bindings-uniffi")]
impl SameVersion for ::uniffi::RustBuffer {}

#[cfg(feature = "bindings-napi")]
impl SameVersion for ::napi::Env {}

#[cfg(feature = "bindings-pyo3")]
impl SameVersion for ::pyo3_stub_gen::type_info::PyClassInfo {}

#[cfg(feature = "bindings-wasm")]
impl SameVersion for ::wasm_bindgen::JsValue {}

#[doc(hidden)]
pub const fn same_version<T: SameVersion>() {}
