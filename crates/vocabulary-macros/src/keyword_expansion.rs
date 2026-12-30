use std::collections::HashSet;

use proc_macro2::TokenStream;
use quote::quote;

use crate::basic::enums::KeywordId;
use crate::basic::structs::Ability;

pub struct KeywordExpansion {
    id: KeywordId,
    redundant: bool,
    no_const: bool,
    params: Vec<syn::Ident>,
    item: syn::ItemFn,
    abilities: Vec<Ability>,
}

impl KeywordExpansion {
    pub(crate) fn try_from_tokens(attr: TokenStream, item: TokenStream) -> syn::Result<Self> {
        let (id, redundant, no_const) = Self::id_from(attr)?;
        let item: syn::ItemFn = syn::parse2(item)?;
        Self::try_from_item(id, redundant, no_const, item)
    }

    pub(crate) fn try_from_item(
        id: KeywordId,
        redundant: bool,
        no_const: bool,
        item: syn::ItemFn,
    ) -> syn::Result<Self> {
        let params = Self::signature(&item)?;
        let abilities = Self::abilities_from(&item.block.stmts, true)?;
        Ok(Self {
            id,
            redundant,
            no_const,
            params,
            item,
            abilities,
        })
    }

    pub(crate) fn expanded(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
        let expansion = Self::try_from_tokens(attr, item)?;
        Ok(expansion.tokens())
    }

    pub(crate) fn id_from(attr: TokenStream) -> syn::Result<(KeywordId, bool, bool)> {
        let args = Self::arguments(attr)?;
        match args.as_slice() {
            [] => Err(Self::error(
                "#[keyword] needs its CR id, e.g. #[keyword(\"702.67/fortify\")], or the name of a const",
            )),
            [id, rest @ ..] => match Self::marks(rest) {
                Some((redundant, no_const)) => Ok((Self::id_of(id)?, redundant, no_const)),
                None => Err(Self::error(
                    "#[keyword] takes a CR id and, optionally, `redundant` and/or `no_const`",
                )),
            },
        }
    }

    pub(crate) fn marks(args: &[syn::Expr]) -> Option<(bool, bool)> {
        match args {
            [] => Some((false, false)),
            [mark] if Self::is_mark(mark, "redundant") => Some((true, false)),
            [mark] if Self::is_mark(mark, "no_const") => Some((false, true)),
            [first, second]
                if Self::is_mark(first, "redundant") && Self::is_mark(second, "no_const") =>
            {
                Some((true, true))
            }
            [first, second]
                if Self::is_mark(first, "no_const") && Self::is_mark(second, "redundant") =>
            {
                Some((true, true))
            }
            _ => None,
        }
    }

    pub(crate) fn is_mark(arg: &syn::Expr, name: &str) -> bool {
        match arg {
            syn::Expr::Path(path) => path.path.is_ident(name),
            _ => false,
        }
    }

    pub(crate) fn arguments(attr: TokenStream) -> syn::Result<Vec<syn::Expr>> {
        use syn::parse::Parser;
        syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated
            .parse2(attr)
            .map(|args| args.into_iter().collect())
    }

    pub(crate) fn id_of(arg: &syn::Expr) -> syn::Result<KeywordId> {
        match arg {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => Self::check_id(text).map(|()| KeywordId::Generated(text.clone())),
            syn::Expr::Path(_) => Ok(KeywordId::Given(Box::new(arg.clone()))),
            _ => Err(Self::error(
                "#[keyword] takes a CR id string, or the name of a const",
            )),
        }
    }

    pub(crate) fn check_id(text: &syn::LitStr) -> syn::Result<()> {
        let error = syn::Error::new_spanned(text, "#[keyword] id needs an owner and a name");
        Self::is_named_id(text).then_some(()).ok_or(error)
    }

    pub(crate) fn is_named_id(text: &syn::LitStr) -> bool {
        let value = text.value();
        matches!(value.split('/').collect::<Vec<_>>().as_slice(), [owner, name] if !owner.is_empty() && !name.is_empty())
    }

    pub(crate) fn error(message: &str) -> syn::Error {
        let span = proc_macro2::Span::call_site();
        syn::Error::new(span, message)
    }

    pub(crate) fn signature(item: &syn::ItemFn) -> syn::Result<Vec<syn::Ident>> {
        Self::check_return(item)?;
        Self::param_names(item)
    }

    pub(crate) fn check_return(item: &syn::ItemFn) -> syn::Result<()> {
        let message = "a #[keyword] fn returns `logic::Keyword`";
        match &item.sig.output {
            syn::ReturnType::Type(_, ty) if Self::is_keyword_return(ty) => Ok(()),
            syn::ReturnType::Type(_, ty) => Err(syn::Error::new_spanned(ty, message)),
            syn::ReturnType::Default => Err(syn::Error::new_spanned(&item.sig, message)),
        }
    }

    pub(crate) fn is_keyword_return(ty: &syn::Type) -> bool {
        let written = quote!(#ty).to_string().replace(' ', "");
        matches!(
            written.as_str(),
            "logic::Keyword"
                | "Keyword"
                | "magic_vocabulary::logic::Keyword"
                | "::magic_vocabulary::logic::Keyword"
        )
    }

    pub(crate) fn param_names(item: &syn::ItemFn) -> syn::Result<Vec<syn::Ident>> {
        let mapped = item.sig.inputs.iter().map(|input| match input {
            syn::FnArg::Typed(syn::PatType { pat, .. }) => match pat.as_ref() {
                syn::Pat::Ident(ident) => Ok(ident.ident.clone()),
                _ => Err(syn::Error::new_spanned(
                    pat,
                    "a #[keyword] parameter is a name",
                )),
            },
            syn::FnArg::Receiver(receiver) => Err(syn::Error::new_spanned(
                receiver,
                "a #[keyword] fn takes no `self`",
            )),
        });
        mapped.collect()
    }

    pub(crate) fn abilities_from(
        stmts: &[syn::Stmt],
        allow_empty: bool,
    ) -> syn::Result<Vec<Ability>> {
        Self::reject_lets(stmts)?;
        let abilities = Self::collect_abilities(stmts)?;
        Self::non_empty(abilities, allow_empty)
    }

    pub(crate) fn reject_lets(stmts: &[syn::Stmt]) -> syn::Result<()> {
        Self::reject_trailing_let(stmts)?;
        Self::reject_unused_lets(stmts)
    }

    pub(crate) fn reject_unused_lets(stmts: &[syn::Stmt]) -> syn::Result<()> {
        for (index, stmt) in stmts.iter().enumerate() {
            let syn::Stmt::Local(local) = stmt else {
                continue;
            };
            let names = Self::names_of(&local.pat);
            let read = stmts
                .iter()
                .skip(index)
                .skip(1)
                .any(|after| Self::names_of(after).iter().any(|word| names.contains(word)));
            if !read {
                return Err(syn::Error::new_spanned(
                    local,
                    "a `let` line of a #[keyword] body no ability reads",
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn reject_trailing_let(stmts: &[syn::Stmt]) -> syn::Result<()> {
        match stmts.last() {
            Some(syn::Stmt::Local(local)) => Err(syn::Error::new_spanned(
                local,
                "a `let` line of a #[keyword] body comes before an ability",
            )),
            _ => Ok(()),
        }
    }

    pub(crate) fn collect_abilities(stmts: &[syn::Stmt]) -> syn::Result<Vec<Ability>> {
        let indexed = stmts.iter().enumerate();
        indexed
            .filter_map(|(index, stmt)| {
                Self::ability_at(stmts.get(..index).unwrap_or_default(), stmt)
            })
            .collect()
    }

    pub(crate) fn ability_at(
        before: &[syn::Stmt],
        stmt: &syn::Stmt,
    ) -> Option<syn::Result<Ability>> {
        let expr = match stmt {
            syn::Stmt::Local(_) => return None,
            syn::Stmt::Expr(expr, _) => quote!(#expr),
            syn::Stmt::Macro(stmt) => {
                let mac = &stmt.mac;
                quote!(#mac)
            }
            syn::Stmt::Item(item) => {
                return Some(Err(syn::Error::new_spanned(
                    item,
                    "a #[keyword] body holds only `let` lines and abilities",
                )));
            }
        };
        let lets = Self::lets_used_by(before, &expr);
        Some(Ok(Ability { lets, expr }))
    }

    pub(crate) fn lets_used_by(before: &[syn::Stmt], expr: &TokenStream) -> Vec<syn::Local> {
        let mut used = Self::names_of(expr);
        Self::read_lets(Self::lets_in(before), &mut used).into_iter().rev().collect()
    }

    pub(crate) fn read_lets(lets: Vec<&syn::Local>, used: &mut HashSet<String>) -> Vec<syn::Local> {
        let mut kept = Vec::new();
        for local in lets.into_iter().rev() {
            if Self::names_of(&local.pat).iter().any(|name| used.contains(name)) {
                used.extend(Self::names_of(local));
                kept.push(local.clone());
            }
        }
        kept
    }

    pub(crate) fn lets_in(stmts: &[syn::Stmt]) -> Vec<&syn::Local> {
        let mut lets = Vec::new();
        for stmt in stmts {
            if let syn::Stmt::Local(local) = stmt {
                lets.push(local);
            }
        }
        lets
    }

    pub(crate) fn names_of(tokens: &impl quote::ToTokens) -> HashSet<String> {
        let text = quote!(#tokens).to_string();
        Self::words(&text)
    }

    pub(crate) fn words(text: &str) -> HashSet<String> {
        let split = text.split(|ch: char| !(ch.is_alphanumeric() || ch == '_'));
        split.filter(|word| !word.is_empty()).map(str::to_owned).collect()
    }

    pub(crate) fn non_empty(
        abilities: Vec<Ability>,
        allow_empty: bool,
    ) -> syn::Result<Vec<Ability>> {
        if abilities.is_empty() && !allow_empty {
            Err(Self::error("a #[keyword] fn needs at least one ability"))
        } else {
            Ok(abilities)
        }
    }

    pub(crate) fn ability_block(params: &[syn::Ident], ability: &Ability) -> TokenStream {
        let Ability { lets, expr } = ability;
        let prelude = Self::prelude(params);
        quote!({
            #prelude
            #(#lets)*
            ::magic_vocabulary::terms::IntoModifications::into_modifications(#expr)
        })
    }

    pub(crate) fn prelude(params: &[syn::Ident]) -> TokenStream {
        let destructure = Self::destructure(params);
        let reads = Self::reads(params);
        quote!(#destructure #(#reads)*)
    }

    pub(crate) fn destructure(params: &[syn::Ident]) -> TokenStream {
        if params.is_empty() {
            TokenStream::new()
        } else {
            quote!(let (#(#params,)*) = __keyword_params.clone();)
        }
    }

    pub(crate) fn const_name(&self) -> syn::Ident {
        let name = self.item.sig.ident.to_string().to_uppercase();
        syn::Ident::new(&name, proc_macro2::Span::call_site())
    }

    pub(crate) fn id_parts(&self) -> (TokenStream, TokenStream) {
        let name = self.const_name();
        if self.no_const {
            return match &self.id {
                KeywordId::Generated(text) => (
                    quote! {
                        const ID: ::magic_vocabulary::terms::KeywordId = ::magic_vocabulary::terms::KeywordId(#text);
                    },
                    quote!(ID),
                ),
                KeywordId::Given(expr) => (TokenStream::new(), quote!(#expr)),
            };
        }
        match &self.id {
            KeywordId::Generated(text) => (
                quote! {
                    pub const #name: ::magic_vocabulary::terms::KeywordId = ::magic_vocabulary::terms::KeywordId(#text);
                    const ID: ::magic_vocabulary::terms::KeywordId = #name;
                },
                quote!(ID),
            ),
            KeywordId::Given(expr) => {
                let is_id = matches!(&**expr, syn::Expr::Path(path) if path.path.is_ident("ID"));
                if is_id {
                    (
                        quote!(pub const #name: ::magic_vocabulary::terms::KeywordId = #expr;),
                        quote!(#expr),
                    )
                } else {
                    (
                        quote!(pub const #name: ::magic_vocabulary::terms::KeywordId = #expr;),
                        quote!(#name),
                    )
                }
            }
        }
    }

    pub(crate) fn blocks(&self) -> Vec<TokenStream> {
        let blocks =
            self.abilities.iter().map(|ability| Self::ability_block(&self.params, ability));
        blocks.collect()
    }

    pub(crate) fn tokens(&self) -> TokenStream {
        let (const_item, id_expr) = self.id_parts();
        let function = self.function(&id_expr, &self.blocks());
        quote!(#const_item #function)
    }

    pub(crate) fn function(&self, id_expr: &TokenStream, blocks: &[TokenStream]) -> TokenStream {
        let (header, call) = (self.header(), self.call(id_expr, blocks));
        quote!(#header { #call })
    }

    pub(crate) fn header_tokens(item: &syn::ItemFn, sig: &syn::Signature) -> TokenStream {
        let (vis, attrs) = (&item.vis, &item.attrs);
        quote!(#(#attrs)* #[must_use] #vis #sig)
    }

    pub(crate) fn call(&self, id_expr: &TokenStream, blocks: &[TokenStream]) -> TokenStream {
        let data = &self.params;
        let mark = self.redundant.then(|| quote!(.redundant()));
        quote! {
            ::magic_vocabulary::logic::Keyword::from_plain(#id_expr, {
                let __keyword_params = (#(#data,)*);
                let abilities: Vec<Vec<::magic_vocabulary::terms::Modification>> = vec![#(#blocks),*];
                abilities.concat()
            })
            #mark
        }
    }
}
#[rustfmt::skip]
impl KeywordExpansion {
    pub(crate) fn reads(params: &[syn::Ident]) -> Vec<TokenStream> {
        params.iter().map(|param| quote!(let _ = &#param;)).collect()
    }

    pub(crate) fn header(&self) -> TokenStream {
        Self::header_tokens(&self.item, &self.item.sig)
    }
}

#[cfg(test)]
mod tests {
    use super::KeywordExpansion;
    use quote::quote;

    #[test]
    fn test_usage() {
        let input = quote! {
            pub fn fortify(cost: logic::Mana) -> logic::Keyword {
                activated(cost, attach(THIS).to(target(1, land() & controlled_by(YOU))))
                    .only_as_a_sorcery()
            }
        };
        let expanded =
            KeywordExpansion::expanded(quote!("702.67/fortify"), input).unwrap().to_string();
        assert!(expanded.contains("pub const FORTIFY : :: magic_vocabulary :: terms :: KeywordId"));
        assert!(
            expanded.contains("const ID : :: magic_vocabulary :: terms :: KeywordId = FORTIFY")
        );
        assert!(expanded.contains("KeywordId (\"702.67/fortify\")"));
        assert!(expanded.contains("# [must_use]"));
        assert!(expanded.contains("pub fn fortify"));
        assert!(expanded.contains("from_plain (ID , { let __keyword_params = (cost ,)"));
        assert!(expanded.contains("let (cost ,) = __keyword_params . clone ()"));
        assert!(expanded.contains("IntoModifications :: into_modifications"));
        assert!(expanded.contains("only_as_a_sorcery"));
        assert!(!expanded.contains("redundant"));
    }

    #[test]
    fn test_usage_redundant_mark() {
        let input = quote! {
            pub fn flying() -> logic::Keyword {
                attach(THIS).to(target(1, land()))
            }
        };
        let expanded = KeywordExpansion::expanded(quote!("702.9/flying", redundant), input)
            .unwrap()
            .to_string();
        assert!(expanded.contains("pub const FLYING : :: magic_vocabulary :: terms :: KeywordId"));
        assert!(expanded.contains("from_plain (ID , { let __keyword_params = ()"));
        assert!(expanded.contains(". redundant ()"));
        let unknown = quote!("702.9/flying", other);
        assert!(
            KeywordExpansion::expanded(
                unknown,
                quote!(
                    pub fn f() -> logic::Keyword {
                        x
                    }
                )
            )
            .is_err()
        );
    }

    #[test]
    fn test_usage_without_a_constant() {
        let input = quote! {
            pub fn solved(ability: logic::Ability) -> logic::Keyword {
                THIS.has(ability)
            }
        };
        let expanded = KeywordExpansion::expanded(quote!("702.169/solved", no_const), input)
            .unwrap()
            .to_string();
        assert!(
            !expanded.contains("pub const SOLVED"),
            "no constant is written: {expanded}"
        );
        assert!(expanded.contains("const ID : :: magic_vocabulary :: terms :: KeywordId"));
        assert!(expanded.contains("KeywordId (\"702.169/solved\")"));
        assert!(expanded.contains("from_plain (ID ,"));
        let both = KeywordExpansion::expanded(
            quote!("702.169/solved", redundant, no_const),
            quote! {
                pub fn solved(ability: logic::Ability) -> logic::Keyword {
                    THIS.has(ability)
                }
            },
        )
        .unwrap()
        .to_string();
        assert!(!both.contains("pub const SOLVED"));
        assert!(both.contains(". redundant ()"));
    }

    #[test]
    fn test_usage_two_abilities_and_let() {
        let input = quote! {
            pub fn conspire(cost: logic::Mana, n: u32) -> logic::Keyword {
                let twice = n * 2;
                additional_cost(ID).may(tap(twice, creature()));
                when(THIS.provided(CAST), |_| copy(THIS))
            }
        };
        let expanded = KeywordExpansion::expanded(quote!(ID), input).unwrap().to_string();
        assert!(
            expanded
                .contains("pub const CONSPIRE : :: magic_vocabulary :: terms :: KeywordId = ID")
        );
        assert!(expanded.contains("from_plain (ID , { let __keyword_params = (cost , n ,)"));
        assert_eq!(
            expanded.matches("IntoModifications :: into_modifications").count(),
            2
        );
        assert_eq!(expanded.matches("let twice").count(), 1);
        assert!(expanded.contains("let _ = & cost"));
        assert!(expanded.contains("let _ = & n"));
    }

    #[test]
    fn test_usage_empty_body_for_a_mark() {
        let expanded = KeywordExpansion::expanded(
            quote!("702.106/hidden-agenda"),
            quote! {
                pub fn hidden_agenda() -> logic::Keyword {}
            },
        )
        .unwrap()
        .to_string();
        assert!(
            expanded.contains("vec ! []"),
            "expected an empty vec, got: {expanded}"
        );
        assert!(expanded.contains("KeywordId (\"702.106/hidden-agenda\")"));
    }

    #[test]
    fn test_usage_rejects_unused_let() {
        let input = quote! {
            pub fn fortify(cost: logic::Mana) -> logic::Keyword {
                let unused = 3;
                activated(cost, attach(THIS).to(target(1, land())))
            }
        };
        let error = KeywordExpansion::expanded(quote!("702.67/fortify"), input)
            .err()
            .map_or_else(String::new, |error| error.to_string());
        assert!(error.contains("no ability reads"));
    }

    #[test]
    fn test_usage_empty_body_with_params_is_data_only() {
        let expanded = KeywordExpansion::expanded(
            quote!("702.5/enchant"),
            quote! {
                pub fn enchant(filter: logic::Filter) -> logic::Keyword {}
            },
        )
        .unwrap()
        .to_string();
        assert!(expanded.contains("from_plain (ID , { let __keyword_params = (filter ,)"));
        assert!(
            expanded.contains("vec ! []"),
            "expected an empty vec, got: {expanded}"
        );
    }

    #[test]
    fn test_usage_rejects_wrong_return() {
        let wrong_return = quote! {
            pub fn fortify(cost: logic::Mana) -> u32 {
                activated(cost, attach(THIS).to(target(1, land())))
            }
        };
        assert!(KeywordExpansion::expanded(quote!("702.67/fortify"), wrong_return).is_err());
    }

    #[test]
    fn test_usage_from_outside_the_vocabulary_crate() {
        let expanded = KeywordExpansion::expanded(
            quote!("moss/overgrow"),
            quote! {
                pub fn overgrow(n: u32) -> Keyword {
                    whenever(THIS.provided(DEAL_COMBAT_DAMAGE), |_| YOU.mill(n))
                }
            },
        )
        .unwrap()
        .to_string();
        assert!(
            expanded.contains("pub const OVERGROW : :: magic_vocabulary :: terms :: KeywordId"),
            "{expanded}"
        );
        assert!(
            expanded.contains("KeywordId (\"moss/overgrow\")"),
            "{expanded}"
        );
        assert!(
            expanded.contains(":: magic_vocabulary :: logic :: Keyword :: from_plain"),
            "{expanded}"
        );
        assert!(
            expanded.contains(":: magic_vocabulary :: terms :: IntoModifications"),
            "{expanded}"
        );
        assert!(
            !expanded.contains("crate ::"),
            "no crate-local path leaks outside: {expanded}"
        );
        for refused in [
            quote!(""),
            quote!("overgrow"),
            quote!("/overgrow"),
            quote!("moss/"),
        ] {
            assert!(
                KeywordExpansion::expanded(
                    refused,
                    quote! {
                        pub fn overgrow(n: u32) -> Keyword {
                            x
                        }
                    }
                )
                .is_err(),
                "an id with no owner or no name is refused"
            );
        }
    }

    #[test]
    fn test_usage_card_text_param_is_an_ordinary_param() {
        let expanded = KeywordExpansion::expanded(
            quote!(ID),
            quote! {
                pub fn backup(n: i32, text: terms::CardText) -> logic::Keyword {
                    when(THIS.provided(ENTER), |_| put_counters(n, text.below()))
                }
            },
        )
        .unwrap()
        .to_string();
        assert!(
            expanded.contains("pub fn backup (n : i32 , text : terms :: CardText)"),
            "every parameter is passed by the caller, as a plain fn: {expanded}"
        );
        assert!(
            expanded.contains("from_plain (ID , { let __keyword_params = (n , text ,)"),
            "the abilities are built when the keyword is written: {expanded}"
        );
    }
}
