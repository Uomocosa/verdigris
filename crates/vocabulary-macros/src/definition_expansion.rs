use proc_macro2::TokenStream;
use quote::quote;

pub struct DefinitionExpansion {
    id: syn::LitStr,
    item: syn::ItemFn,
}

impl DefinitionExpansion {
    pub(crate) fn try_from_tokens(attr: TokenStream, item: TokenStream) -> syn::Result<Self> {
        let id = Self::id_from(attr)?;
        let item: syn::ItemFn = syn::parse2(item)?;
        Self::check_item(&item)?;
        Ok(Self { id, item })
    }

    pub(crate) fn expanded(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
        let expansion = Self::try_from_tokens(attr, item)?;
        Ok(expansion.tokens())
    }

    pub(crate) fn id_from(attr: TokenStream) -> syn::Result<syn::LitStr> {
        let literal: syn::LitStr = syn::parse2(attr)?;
        Self::check_id(&literal)?;
        Ok(literal)
    }

    pub(crate) fn check_id(text: &syn::LitStr) -> syn::Result<()> {
        let error = syn::Error::new_spanned(text, "#[definition] id needs an owner and a name");
        Self::is_named_id(text).then_some(()).ok_or(error)
    }

    pub(crate) fn is_named_id(text: &syn::LitStr) -> bool {
        let value = text.value();
        matches!(value.split('/').collect::<Vec<_>>().as_slice(), [owner, name] if !owner.is_empty() && !name.is_empty())
    }

    pub(crate) fn check_item(item: &syn::ItemFn) -> syn::Result<()> {
        Self::check_no_inputs(item)?;
        Self::check_return(item)
    }

    pub(crate) fn check_no_inputs(item: &syn::ItemFn) -> syn::Result<()> {
        if item.sig.inputs.is_empty() {
            Ok(())
        } else {
            Err(syn::Error::new_spanned(
                &item.sig.inputs,
                "a #[definition] fn takes no arguments",
            ))
        }
    }

    pub(crate) fn check_return(item: &syn::ItemFn) -> syn::Result<()> {
        let message = "a #[definition] fn returns `logic::Definition`";
        match &item.sig.output {
            syn::ReturnType::Type(_, ty) if Self::is_definition_return(ty) => Ok(()),
            syn::ReturnType::Type(_, ty) => Err(syn::Error::new_spanned(ty, message)),
            syn::ReturnType::Default => Err(syn::Error::new_spanned(&item.sig, message)),
        }
    }

    pub(crate) fn is_definition_return(ty: &syn::Type) -> bool {
        let syn::Type::Path(path) = ty else {
            return false;
        };
        path.path.segments.last().is_some_and(|segment| segment.ident == "Definition")
    }

    pub(crate) fn const_name(item: &syn::ItemFn) -> syn::Ident {
        let name = item.sig.ident.to_string().to_uppercase();
        syn::Ident::new(&name, proc_macro2::Span::call_site())
    }

    pub(crate) fn return_ty(&self) -> TokenStream {
        match &self.item.sig.output {
            syn::ReturnType::Type(_, ty) => quote!(#ty),
            syn::ReturnType::Default => quote!(::magic_vocabulary::logic::Definition),
        }
    }

    pub(crate) fn const_tokens(&self) -> TokenStream {
        let (name, docs, return_ty, id) = (
            Self::const_name(&self.item),
            Self::doc_attrs(&self.item),
            self.return_ty(),
            &self.id,
        );
        quote! {
            #(#docs)*
            pub const #name: #return_ty = ::magic_vocabulary::logic::Definition::new(
                ::magic_vocabulary::terms::DefinitionId(#id),
                default,
            );
        }
    }

    pub(crate) fn fn_tokens(&self) -> TokenStream {
        let (signature, block) = (&self.item.sig, &self.item.block);
        quote! {
            #[must_use]
            #signature #block
        }
    }

    pub(crate) fn default_tokens(&self) -> TokenStream {
        let fn_name = &self.item.sig.ident;
        quote! {
            fn default() -> ::magic_vocabulary::logic::Definition {
                #fn_name().into()
            }
        }
    }

    pub(crate) fn tokens(&self) -> TokenStream {
        let (const_part, fn_part, default_part) =
            (self.const_tokens(), self.fn_tokens(), self.default_tokens());
        quote! { #const_part #fn_part #default_part }
    }
}

#[rustfmt::skip]
impl DefinitionExpansion {
    pub(crate) fn doc_attrs(item: &syn::ItemFn) -> Vec<&syn::Attribute> {
        item.attrs.iter().filter(|attr| attr.path().is_ident("doc")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::DefinitionExpansion;
    use quote::quote;

    #[test]
    fn test_usage() {
        let input = quote! {
            pub fn attack() -> Definition<events::Attack> {
                events::Attack::happens()
            }
        };
        let expanded =
            DefinitionExpansion::expanded(quote!("508.3a/attack"), input).unwrap().to_string();
        assert!(
            expanded.contains(
                "pub const ATTACK : Definition < events :: Attack > = :: magic_vocabulary :: logic :: Definition :: new (:: magic_vocabulary :: terms :: DefinitionId (\"508.3a/attack\") , default ,)"
            ),
            "{expanded}"
        );
        assert!(expanded.contains("fn attack () -> Definition < events :: Attack >"));
        assert!(
            !expanded.contains("pub fn attack"),
            "the fn is private: {expanded}"
        );
        assert!(expanded.contains("fn default () -> :: magic_vocabulary :: logic :: Definition"));
        assert!(expanded.contains("attack () . into ()"));
    }

    #[test]
    fn test_usage_plain_definition() {
        let input = quote! {
            pub fn come_under_control() -> logic::Definition {
                events::GainControl::happens()
            }
        };
        let expanded = DefinitionExpansion::expanded(quote!("110.2/come-under-control"), input)
            .unwrap()
            .to_string();
        assert!(
            expanded.contains("pub const COME_UNDER_CONTROL : logic :: Definition"),
            "{expanded}"
        );
    }

    #[test]
    fn test_usage_rejects() {
        for refused in [
            quote!(""),
            quote!("attack"),
            quote!("/attack"),
            quote!("508.3a/"),
        ] {
            assert!(
                DefinitionExpansion::expanded(
                    refused,
                    quote! {
                        pub fn attack() -> Definition {
                            x
                        }
                    }
                )
                .is_err(),
                "an id with no owner or no name is refused"
            );
        }
        let with_arg = quote! {
            pub fn attack(n: u32) -> Definition {
                x
            }
        };
        assert!(DefinitionExpansion::expanded(quote!("508.3a/attack"), with_arg).is_err());
        let wrong_return = quote! {
            pub fn attack() -> u32 {
                3
            }
        };
        assert!(DefinitionExpansion::expanded(quote!("508.3a/attack"), wrong_return).is_err());
    }
}
