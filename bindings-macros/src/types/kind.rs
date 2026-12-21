use syn::{
    Ident, Token, parenthesized,
    parse::{Parse, ParseStream},
};

use crate::types::{
    class_flavor::ClassFlavor, error_flavor::ErrorFlavor, method_flavor::MethodFlavor,
    structure_flavor::StructureFlavor,
};

pub enum Kind {
    Enumeration,
    Structure(StructureFlavor),
    Class(ClassFlavor),
    Alias,
    Implementation,
    Method(MethodFlavor),
    Error(ErrorFlavor),
}

impl Parse for Kind {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let identifier: Ident = input.parse()?;
        let kind = match identifier.to_string().as_str() {
            "Enumeration" => {
                ensure_no_arguments(input, "Enumeration")?;
                Kind::Enumeration
            },
            "Structure" => Kind::Structure(parse_flavor(
                input,
                "Structure",
                &[("Plain", StructureFlavor::Plain), ("Class", StructureFlavor::Class)],
            )?),
            "Class" => Kind::Class(parse_flavor(
                input,
                "Class",
                &[("Plain", ClassFlavor::Plain), ("Stream", ClassFlavor::Stream)],
            )?),
            "Alias" => {
                ensure_no_arguments(input, "Alias")?;
                Kind::Alias
            },
            "Implementation" => {
                ensure_no_arguments(input, "Implementation")?;
                Kind::Implementation
            },
            "Method" => Kind::Method(parse_flavor(
                input,
                "Method",
                &[
                    ("Plain", MethodFlavor::Plain),
                    ("Constructor", MethodFlavor::Constructor),
                    ("Factory", MethodFlavor::Factory),
                    ("FactoryWithCallback", MethodFlavor::FactoryWithCallback),
                    ("Getter", MethodFlavor::Getter),
                    ("Setter", MethodFlavor::Setter),
                    ("StreamNext", MethodFlavor::StreamNext),
                ],
            )?),
            "Error" => Kind::Error(parse_flavor(
                input,
                "Error",
                &[("Plain", ErrorFlavor::Plain), ("Flat", ErrorFlavor::Flat)],
            )?),
            other => {
                return Err(syn::Error::new(
                    identifier.span(),
                    format!(
                        "Unknown mirai_bindings::export kind: {other}, expected one of `Enumeration`, `Structure`, `Class`, `Alias`, `Implementation`, `Method`, `Error`"
                    ),
                ));
            },
        };
        if input.peek(Token![,]) {
            return Err(input.error("Bindings::export accepts a single kind argument"));
        }
        Ok(kind)
    }
}

fn parse_flavor<Flavor: Copy>(
    input: ParseStream,
    kind_name: &str,
    flavors: &[(&str, Flavor)],
) -> syn::Result<Flavor> {
    if !input.peek(syn::token::Paren) {
        return Ok(flavors[0].1);
    }
    let content;
    parenthesized!(content in input);
    let flavor_identifier: Ident = content.parse()?;
    let name = flavor_identifier.to_string();
    flavors.iter().find(|(flavor_name, _)| *flavor_name == name).map(|(_, flavor)| *flavor).ok_or_else(|| {
        let expected: Vec<String> = flavors.iter().map(|(flavor_name, _)| format!("`{flavor_name}`")).collect();
        syn::Error::new(
            flavor_identifier.span(),
            format!("Unknown {kind_name} flavor: {name}, expected one of {}", expected.join(", ")),
        )
    })
}

fn ensure_no_arguments(
    input: ParseStream,
    kind_name: &str,
) -> syn::Result<()> {
    if input.peek(syn::token::Paren) {
        return Err(input.error(format!("Kind `{kind_name}` does not accept arguments")));
    }
    Ok(())
}
