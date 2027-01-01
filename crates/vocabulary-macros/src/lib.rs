use proc_macro::TokenStream;
use quote::format_ident;
use quote::quote;

use crate::definition_expansion::DefinitionExpansion;
use crate::keyword_expansion::KeywordExpansion;

#[path = "__basic__/mod.rs"]
mod basic;

mod definition_expansion;
mod keyword_expansion;

#[proc_macro_attribute]
pub fn keyword(attr: TokenStream, item: TokenStream) -> TokenStream {
    KeywordExpansion::expanded(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_attribute]
pub fn definition(attr: TokenStream, item: TokenStream) -> TokenStream {
    DefinitionExpansion::expanded(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(EventArgs, attributes(arg))]
pub fn derive_event_args(input: TokenStream) -> TokenStream {
    EventArgsExpansion::expanded(input.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

pub(crate) struct EventArgsExpansion {
    name: syn::Ident,
    fields: Vec<(syn::Ident, syn::Type)>,
    all_arg: bool,
    would_be_controller: Option<syn::Ident>,
}

impl TryFrom<syn::DeriveInput> for EventArgsExpansion {
    type Error = syn::Error;

    fn try_from(input: syn::DeriveInput) -> Result<Self, Self::Error> {
        let syn::Data::Struct(data) = input.data else {
            return Err(syn::Error::new(
                input.ident.span(),
                "`#[derive(EventArgs)]` needs a struct",
            ));
        };
        let syn::Fields::Named(named) = data.fields else {
            return Err(syn::Error::new(
                input.ident.span(),
                "`#[derive(EventArgs)]` needs named fields",
            ));
        };
        let mut fields = Vec::new();
        let mut would_be_controller = None;
        let total = named.named.len();
        for field in named.named {
            let mut is_arg = false;
            let mut is_controller = false;
            for attr in &field.attrs {
                if attr.path().is_ident("arg") {
                    is_arg = true;
                    let _ = attr.parse_nested_meta(|meta| {
                        if meta.path.is_ident("would_be_controller") {
                            is_controller = true;
                        }
                        Ok(())
                    });
                }
            }
            if !is_arg {
                continue;
            }
            let Some(name) = field.ident else { continue };
            if is_controller {
                would_be_controller = Some(name.clone());
            }
            fields.push((name, field.ty));
        }
        let all_arg = fields.len() == total;
        Ok(Self {
            name: input.ident,
            fields,
            all_arg,
            would_be_controller,
        })
    }
}

impl EventArgsExpansion {
    pub(crate) fn expanded(
        tokens: proc_macro2::TokenStream,
    ) -> syn::Result<proc_macro2::TokenStream> {
        let input: syn::DeriveInput = syn::parse2(tokens)?;
        Self::try_from(input)?.into_tokens()
    }

    pub(crate) fn const_name(field: &syn::Ident) -> syn::Ident {
        let mut upper = String::with_capacity(field.to_string().len());
        for (index, ch) in field.to_string().chars().enumerate() {
            if index > 0 && ch.is_ascii_uppercase() {
                upper.push('_');
            }
            upper.push(ch.to_ascii_uppercase());
        }
        format_ident!("{upper}", span = field.span())
    }

    pub(crate) fn into_tokens(self) -> syn::Result<proc_macro2::TokenStream> {
        let name = &self.name;
        let consts = self.fields.iter().map(|(field, _)| {
            let upper = Self::const_name(field);
            let text = field.to_string();
            quote!(pub const #upper: crate::terms::ArgId = crate::terms::ArgId(#text);)
        });
        let uppers = self.fields.iter().map(|(field, _)| Self::const_name(field));
        let roles_name = format_ident!("{}Roles", name);
        let role_methods = self.fields.iter().map(|(field, _)| {
            let upper = Self::const_name(field);
            quote!(
                #[must_use]
                pub fn #field(self) -> crate::terms::ArgRef {
                    crate::terms::ArgRef::TriggerArg(#name::#upper)
                }
            )
        });
        let reads = self.fields.iter().map(|(field, ty)| {
            let text = field.to_string();
            if Self::is_option(ty) {
                quote!(#text => self.#field.map(crate::logic::ArgValue::from))
            } else {
                quote!(#text => Some(crate::logic::ArgValue::from(self.#field.clone())))
            }
        });
        let mut kinds = Vec::with_capacity(self.fields.len());
        let mut bindings = Vec::with_capacity(self.fields.len());
        let mut builds = Vec::with_capacity(self.fields.len());
        for (index, (field, ty)) in self.fields.iter().enumerate() {
            let binding = format_ident!("__arg_{index}", span = field.span());
            let (kind, read) = Self::kind_and_read(ty, &binding)?;
            kinds.push(kind);
            bindings.push(binding);
            builds.push(quote!(#field: #read));
        }
        let from_args = self.all_arg.then(|| {
            quote!(
                fn from_args(values: &[crate::logic::ArgValue]) -> Option<Self> {
                    let [#(#bindings,)*] = values else { return None };
                    Some(Self { #(#builds,)* })
                }
            )
        });
        let would_be_controller = self.would_be_controller.as_ref().map_or_else(
            || quote!(None),
            |field| {
                let upper = Self::const_name(field);
                quote!(Some(Self::#upper))
            },
        );
        Ok(quote! {
            impl #name {
                #(#consts)*
            }
            #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
            pub struct #roles_name;
            impl #roles_name {
                #(#role_methods)*
            }
            impl crate::logic::RoleSet for #name {
                type Handle = #roles_name;
            }
            impl crate::logic::event_args::EventArgs for #name {
                const WOULD_BE_CONTROLLER: Option<crate::terms::ArgId> = #would_be_controller;
                fn arg(&self, id: crate::terms::ArgId) -> Option<crate::logic::ArgValue> {
                    match *id {
                        #(#reads,)*
                        _ => None,
                    }
                }
                fn args() -> &'static [crate::terms::ArgId] {
                    &[#(Self::#uppers,)*]
                }
                fn kinds() -> &'static [crate::terms::ArgKind] {
                    &[#(#kinds,)*]
                }
                #from_args
            }
        })
    }

    pub(crate) fn kind_and_read(
        ty: &syn::Type,
        value: &syn::Ident,
    ) -> syn::Result<(proc_macro2::TokenStream, proc_macro2::TokenStream)> {
        let syn::Type::Path(path) = ty else {
            return Err(syn::Error::new_spanned(ty, "unsupported #[arg] type"));
        };
        let Some(last) = path.path.segments.last() else {
            return Err(syn::Error::new_spanned(ty, "unsupported #[arg] type"));
        };
        match last.ident.to_string().as_str() {
            "Entity" => Ok((
                quote!(crate::terms::ArgKind::Entity),
                quote!(#value.entity()?),
            )),
            "CardId" => Ok((
                quote!(crate::terms::ArgKind::Entity),
                quote!(#ty(#value.entity()?)),
            )),
            "PlayerId" => Ok((
                quote!(crate::terms::ArgKind::Player),
                quote!(#value.player()?),
            )),
            "ObjectOrPlayer" => Ok((
                quote!(crate::terms::ArgKind::ObjectOrPlayer),
                quote!(#value.object_or_player()?),
            )),
            "u32" => Ok((
                quote!(crate::terms::ArgKind::Amount),
                quote!(#value.amount()?),
            )),
            "EventId" => Ok((
                quote!(crate::terms::ArgKind::Event),
                quote!(#value.event()?),
            )),
            "CounterId" => Ok((
                quote!(crate::terms::ArgKind::Counter),
                quote!(#value.counter()?),
            )),
            "Option" => {
                Self::require_entity_argument(ty, last)?;
                Ok((
                    quote!(crate::terms::ArgKind::Entity),
                    quote!(Some(#value.entity()?)),
                ))
            }
            "Vec" => {
                Self::require_entity_argument(ty, last)?;
                Ok((
                    quote!(crate::terms::ArgKind::Entities),
                    quote!(#value.entities()?),
                ))
            }
            _ => Err(syn::Error::new_spanned(ty, "unsupported #[arg] type")),
        }
    }

    pub(crate) fn is_option(ty: &syn::Type) -> bool {
        matches!(
            ty,
            syn::Type::Path(path)
                if path.path.segments.last().is_some_and(|segment| segment.ident == "Option")
        )
    }

    pub(crate) fn require_entity_argument(
        ty: &syn::Type,
        segment: &syn::PathSegment,
    ) -> syn::Result<()> {
        let syn::PathArguments::AngleBracketed(bracketed) = &segment.arguments else {
            return Err(syn::Error::new_spanned(ty, "unsupported #[arg] type"));
        };
        let [syn::GenericArgument::Type(syn::Type::Path(inner))] =
            bracketed.args.iter().collect::<Vec<_>>().as_slice()
        else {
            return Err(syn::Error::new_spanned(ty, "unsupported #[arg] type"));
        };
        if inner.path.segments.last().is_none_or(|segment| segment.ident != "Entity") {
            return Err(syn::Error::new_spanned(ty, "unsupported #[arg] type"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::EventArgsExpansion;
    use quote::quote;

    #[test]
    fn test_usage() {
        let input = quote! {
            struct DealDamage {
                #[arg]
                pub source: Entity,
                #[arg]
                pub amount: u32,
                #[arg]
                pub from: Option<Entity>,
                pub other_field: u8,
            }
        };
        let expanded = EventArgsExpansion::expanded(input).unwrap().to_string();
        assert!(expanded.contains("pub const SOURCE"));
        assert!(expanded.contains("pub const AMOUNT"));
        assert!(expanded.contains("pub const FROM"));
        assert!(expanded.contains("ArgValue :: from (self . source . clone ())"));
        assert!(expanded.contains("self . from . map (crate :: logic :: ArgValue :: from)"));
        assert!(expanded.contains("pub struct DealDamageRoles"));
        assert!(expanded.contains("Default"));
        assert!(expanded.contains("TriggerArg (DealDamage :: SOURCE)"));
        assert!(expanded.contains("type Handle = DealDamageRoles"));
        assert!(!expanded.contains("OTHER_FIELD"));
        assert!(expanded.contains("crate :: terms :: ArgId"));
        assert!(expanded.contains("crate :: logic :: ArgValue :: from"));
        assert!(expanded.contains("Self :: SOURCE"));
        assert!(expanded.contains("fn args"));
        assert!(expanded.contains("fn arg"));
        assert!(expanded.contains("_ => None"));
        assert!(expanded.contains("fn kinds"));
        assert!(expanded.contains("ArgKind :: Entity"));
        assert!(expanded.contains("ArgKind :: Amount"));
        assert!(!expanded.contains("fn from_args"));
        let all_arg = quote! {
            struct Cast {
                #[arg]
                pub spell: Entity,
                #[arg]
                pub caster: PlayerId,
            }
        };
        let expanded_all = EventArgsExpansion::expanded(all_arg).unwrap().to_string();
        assert!(expanded_all.contains("fn kinds"));
        assert!(expanded_all.contains("fn from_args"));
        assert!(expanded_all.contains(". entity ()"));
        assert!(expanded_all.contains(". player ()"));
        let object_or_player_arg = quote! {
            struct BecomeTarget {
                #[arg]
                pub target: ObjectOrPlayer,
                #[arg]
                pub targeted_by: Entity,
            }
        };
        let expanded_object_or_player =
            EventArgsExpansion::expanded(object_or_player_arg).unwrap().to_string();
        assert!(expanded_object_or_player.contains("ArgKind :: ObjectOrPlayer"));
        assert!(expanded_object_or_player.contains(". object_or_player ()"));
        assert!(expanded_object_or_player.contains("fn from_args"));
        let mixed = quote! {
            struct AddPhase {
                #[arg]
                pub player: PlayerId,
                pub phase: Phase,
            }
        };
        let expanded_mixed = EventArgsExpansion::expanded(mixed).unwrap().to_string();
        assert!(expanded_mixed.contains("fn kinds"));
        assert!(!expanded_mixed.contains("fn from_args"));
        let counter_arg = quote! {
            struct RemoveCounters {
                #[arg]
                pub kind: CounterId,
            }
        };
        let expanded_counter = EventArgsExpansion::expanded(counter_arg).unwrap().to_string();
        assert!(expanded_counter.contains("pub const KIND"));
        assert!(expanded_counter.contains("ArgKind :: Counter"));
        assert!(expanded_counter.contains("ArgValue :: from (self . kind . clone ())"));
        let unsupported_arg = quote! {
            struct Odd {
                #[arg]
                pub phase: Phase,
            }
        };
        assert!(EventArgsExpansion::expanded(unsupported_arg).is_err());
    }

    #[test]
    fn test_usage_would_be_controller() {
        let input = quote! {
            struct Play {
                #[arg]
                pub card: Entity,
                #[arg(would_be_controller)]
                pub player: PlayerId,
            }
        };
        let expanded = EventArgsExpansion::expanded(input).unwrap().to_string();
        assert!(expanded.contains("const WOULD_BE_CONTROLLER"));
        assert!(expanded.contains("Some (Self :: PLAYER)"));
        let without = quote! {
            struct DealDamage {
                #[arg]
                pub source: Entity,
            }
        };
        let expanded_without = EventArgsExpansion::expanded(without).unwrap().to_string();
        assert!(expanded_without.contains("WOULD_BE_CONTROLLER"));
        assert!(expanded_without.contains("= None"));
    }

    #[test]
    fn test_usage_rejects_tuple_struct() {
        let input = quote! {
            struct Pair(Entity, u32);
        };
        assert!(EventArgsExpansion::expanded(input).is_err());
    }

    #[test]
    fn test_usage_rejects_enum() {
        let input = quote! {
            enum Choice {
                Heads,
                Tails,
            }
        };
        assert!(EventArgsExpansion::expanded(input).is_err());
    }
}
