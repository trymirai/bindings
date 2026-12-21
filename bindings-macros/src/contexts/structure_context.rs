use syn::{Expr, Ident, Token, parse::ParseStream};

use crate::types::StructureFlavor;

pub struct StructureContext<'item> {
    pub flavor: StructureFlavor,
    pub item: &'item syn::ItemStruct,
    pub defaults: Vec<Option<Expr>>,
}

impl<'item> StructureContext<'item> {
    pub fn new(
        flavor: StructureFlavor,
        item: &'item mut syn::ItemStruct,
    ) -> syn::Result<Self> {
        let mut defaults = Vec::new();
        for field in &mut item.fields {
            let exports: Vec<syn::Attribute> = field
                .attrs
                .extract_if(.., |attribute| {
                    attribute.path().segments.last().is_some_and(|segment| segment.ident == "export")
                })
                .collect();
            let default = match exports.as_slice() {
                [] => None,
                [attribute] => Some(attribute.parse_args_with(default_value)?),
                [_, duplicate, ..] => {
                    return Err(syn::Error::new_spanned(
                        duplicate,
                        "A field accepts one `#[mirai_bindings::export(default = ..)]`",
                    ));
                },
            };
            if let Some(default) = &default
                && !matches!(field.vis, syn::Visibility::Public(_))
            {
                return Err(syn::Error::new_spanned(default, "Only public fields take a default"));
            }
            defaults.push(default);
        }
        Ok(Self {
            flavor,
            item,
            defaults,
        })
    }
}

fn default_value(input: ParseStream) -> syn::Result<Expr> {
    let name: Ident = input.parse()?;
    if name != "default" {
        return Err(syn::Error::new(name.span(), "Expected `#[mirai_bindings::export(default = <value>)]`"));
    }
    input.parse::<Token![=]>()?;
    input.parse()
}
