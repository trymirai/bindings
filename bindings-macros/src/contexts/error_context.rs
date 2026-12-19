use syn::{Token, Variant, punctuated::Punctuated};

use crate::types::ErrorFlavor;

pub enum ErrorShape {
    Unit,
    Data,
    Flat,
}

impl ErrorShape {
    pub fn from_variants(variants: &Punctuated<Variant, Token![,]>) -> Self {
        if variants.iter().all(|variant| matches!(variant.fields, syn::Fields::Unit)) {
            ErrorShape::Unit
        } else {
            ErrorShape::Data
        }
    }
}

pub struct ErrorContext<'item> {
    pub item: &'item syn::ItemEnum,
    pub shape: ErrorShape,
}

impl<'item> ErrorContext<'item> {
    pub fn from_item(
        item: &'item syn::ItemEnum,
        flavor: ErrorFlavor,
    ) -> Self {
        let shape = match flavor {
            ErrorFlavor::Plain => ErrorShape::from_variants(&item.variants),
            ErrorFlavor::Flat => ErrorShape::Flat,
        };
        Self {
            item,
            shape,
        }
    }
}
