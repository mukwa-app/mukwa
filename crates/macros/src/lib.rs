// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Error, FnArg, ImplItem, ImplItemFn, ItemImpl, Pat, ReturnType, Type, parse_macro_input,
    spanned::Spanned,
};

/// Marks a method inside a `#[controller]` impl block as a callback.
#[proc_macro_attribute]
pub fn callback(
    _attr: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    input
}

/// The `#[controller]` attribute generates code to bind Rust methods to callbacks defined in Slint globals.
/// The `#[callback]` attribute marks a method inside a `#[controller]` impl block as a callback.
///
/// ```rust,ignore
/// use mukwa_macros::{callback,controller};
/// use crate::ui::AccountState;
///
/// pub struct AccountController {
///
/// }
///
/// #[controller(AccountState<'a>)]
/// impl AccountController {
///     #[callback]
///     fn load_accounts(&self) {
///
///     }
/// }
/// ```
///
/// This attribute generates a `register_callback` method which binds each method marked with the `#[callback]`
/// attribute to a Slint global with the equivalent name. For example, the above method would be bound to the
/// `load-accounts` callback.
///
/// ```slint
/// global AccountState {
///     callback load-accounts();
/// }
/// ```
#[proc_macro_attribute]
pub fn controller(
    attr: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let global_ty = parse_macro_input!(attr as Type);
    let item = parse_macro_input!(input as ItemImpl);
    let mut callbacks: Vec<TokenStream> = vec![];

    for item in &item.items {
        if let ImplItem::Fn(method) = item {
            let is_callback = method
                .attrs
                .iter()
                .any(|attr| attr.path().is_ident("callback"));
            if !is_callback {
                continue;
            }
            match generate_callback(method) {
                Ok(callback) => {
                    callbacks.push(callback);
                }
                Err(err) => return err.into_compile_error().into(),
            }
        }
    }

    let self_ty = &item.self_ty;
    let (impl_generics, _, where_clause) = item.generics.split_for_impl();
    let stream = quote! {
        #item

        impl #impl_generics #self_ty #where_clause {
            fn register_callbacks<'a, T>(&self,window: &'a T)
            where
                T: ::slint::ComponentHandle,
                #global_ty: ::slint::Global<'a, T>
            {
                use crate::{ToSlintType,TryFromSlintArg};
                #[allow(unused_mut)]
                let global: #global_ty = window.global();
                #(#callbacks)*
            }
        }
    };
    stream.into()
}

fn generate_callback(method: &ImplItemFn) -> Result<TokenStream, syn::Error> {
    if method.sig.asyncness.is_some() {
        return Err(syn::Error::new_spanned(
            &method.sig.ident,
            "callbacks cannot be async",
        ));
    }

    let ident = &method.sig.ident;
    let mut closure_args = vec![];
    let mut conversion_exprs = vec![];
    let mut call_args = vec![];

    for input in &method.sig.inputs {
        let FnArg::Typed(arg) = &input else {
            continue;
        };

        let Pat::Ident(pat_ident) = arg.pat.as_ref() else {
            return Err(Error::new(
                arg.pat.span(),
                "expected a simple argument name (destucturing and _ patterns are not supported in callbacks)",
            ));
        };

        let arg_ident = &pat_ident.ident;
        let arg_ty = &arg.ty;
        let arg_name = arg_ident.to_string();
        let callback_name = ident.to_string();

        let local_ident = format_ident!("__{}", arg_ident);
        closure_args.push(quote!(#pat_ident));
        call_args.push(quote!(#local_ident));

        let conversion = quote! {
            let #local_ident: #arg_ty = match #arg_ident.try_from_arg(){
                Ok(val) => val,
                Err(err) => ::std::panic!("failed to convert argument '{}' in callback '{}': {}",#arg_name,#callback_name,err),
            };
        };
        conversion_exprs.push(conversion);
    }

    let returns_result = match &method.sig.output {
        ReturnType::Type(_, ty) if let Type::Path(type_path) = ty.as_ref() => type_path
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident == "Result"),
        _ => false,
    };

    // #(#closure_args.try_from_arg().expect("Failed to parse argument")),*

    let call_expr = if returns_result {
        quote! {
            match controller.#ident(#(#call_args),*){
                Ok(val) => val.to_slint_type(),
                Err(err) => {
                    //::tracing::warn!("{:?}",err);
                    ::std::default::Default::default()
                }
            }
        }
    } else {
        quote! {
            controller.#ident(#(#call_args),*).to_slint_type()
        }
    };

    let callback_ident = format_ident!("on_{}", ident);
    let stream = quote! {
        global.#callback_ident({
            #[allow(unused_mut)]
            let mut controller = self.clone();
            move |#(#closure_args),*|{
                #(#conversion_exprs)*
                #call_expr
            }
        });
    };
    Ok(stream)
}
