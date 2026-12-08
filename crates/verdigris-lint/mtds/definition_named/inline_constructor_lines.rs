use lele_lint::ItemMarker;
use syn::spanned::Spanned;
use syn::visit::Visit;

pub fn inline_constructor_lines(file: &syn::File) -> Vec<usize> {
    struct Calls {
        lines: Vec<usize>,
    }

    impl<'ast> Visit<'ast> for Calls {
        fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
            if node.attrs.iter().any(|attr| ItemMarker(attr).is_cfg_test()) {
                return;
            }
            syn::visit::visit_item_mod(self, node);
        }

        fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
            if node.attrs.iter().any(|attr| ItemMarker(attr).is_cfg_test()) {
                return;
            }
            syn::visit::visit_item_fn(self, node);
        }

        fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
            if let syn::Expr::Path(path) = &*node.func {
                let mut segments = path.path.segments.iter().rev();
                let method = segments.next();
                let owner = segments.next();
                if method.is_some_and(|segment| segment.ident == "event" || segment.ident == "new")
                    && owner.is_some_and(|segment| segment.ident == "Definition")
                {
                    self.lines.push(node.func.span().start().line);
                }
            }
            syn::visit::visit_expr_call(self, node);
        }
    }

    let mut calls = Calls { lines: Vec::new() };
    calls.visit_file(file);
    calls.lines
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let file = syn::parse_str::<syn::File>(
            "fn build() { let d = logic::Definition::event::<E>(); }\n\
             #[cfg(test)] mod tests { fn build() { let d = logic::Definition::event::<E>(); } }\n",
        )
        .unwrap();
        let lines = rules::definition_named::DefinitionNamed::inline_constructor_lines(&file);
        assert_eq!(lines, [1]);
    }
}
