use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    Ident, Path, Token,
    parse::{Parse, ParseStream},
};

pub struct Setup {
    module: Option<(Ident, Option<Path>)>,
}

impl Parse for Setup {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.is_empty() {
            return Ok(Self {
                module: None,
            });
        }
        let name = input.parse()?;
        let init = if input.parse::<Option<Token![,]>>()?.is_some() {
            Some(input.parse()?)
        } else {
            None
        };
        Ok(Self {
            module: Some((name, init)),
        })
    }
}

impl Setup {
    pub fn expand(&self) -> TokenStream {
        let uniffi = cfg!(feature = "bindings-uniffi").then(|| {
            quote! {
                #[cfg(feature = "bindings-uniffi")]
                ::uniffi::setup_scaffolding!();
                #[cfg(feature = "bindings-uniffi")]
                const _: () = ::mirai_bindings::same_version::<::uniffi::RustBuffer>();
            }
        });
        let napi = cfg!(feature = "bindings-napi").then(|| {
            quote! {
                #[cfg(feature = "bindings-napi")]
                const _: () = ::mirai_bindings::same_version::<::napi::Env>();
            }
        });
        let pyo3 = cfg!(feature = "bindings-pyo3").then(|| {
            let module = self.module.as_ref().map(|(name, init)| {
                let init = init.as_ref().map(|init| quote! { #init(module)?; });
                quote! {
                    #[cfg(feature = "bindings-pyo3")]
                    #[::pyo3::pymodule]
                    fn #name(module: &::pyo3::Bound<'_, ::pyo3::types::PyModule>) -> ::pyo3::PyResult<()> {
                        ::mirai_bindings::register_classes(module)?;
                        #init
                        Ok(())
                    }
                }
            });
            quote! {
                #[cfg(feature = "bindings-pyo3")]
                const _: () = ::mirai_bindings::same_version::<::pyo3_stub_gen::type_info::PyClassInfo>();
                #module
            }
        });
        let wasm = cfg!(feature = "bindings-wasm").then(|| {
            quote! {
                #[cfg(feature = "bindings-wasm")]
                const _: () = ::mirai_bindings::same_version::<::wasm_bindgen::JsValue>();
            }
        });
        quote! { #uniffi #napi #pyo3 #wasm }
    }
}
