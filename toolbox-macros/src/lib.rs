use proc_macro::TokenStream;
use syn::parse_macro_input;
use quote::quote;

#[cfg(feature = "int_cfg_all")]
macro_rules! cfg_all {
    ($cfg:meta => {
        $($item:item)*
    }) => {
        $(
            #[cfg($cfg)]
            $item
        )*
    };
}

#[cfg(feature = "int_cfg_all")]
cfg_all!{
    feature = "export_errorgen" => {
        mod errorgen;

        #[proc_macro]
        pub fn errors(input: TokenStream) -> TokenStream {
            use crate::errorgen::ErrorDefinition;

            let definition = parse_macro_input!(input as ErrorDefinition);

            let visibility = &definition.visibility;
            let name = &definition.name;

            let kind_name = syn::Ident::new(
                &format!("{}Kind", name),
                name.span(),
            );

            let result = &definition.result;

            let generic_name = syn::Ident::new(
                &format!("Generalize{}", name),
                name.span(),
            );

            let variants = definition.entries.iter().map(|entry| {
                let kind = &entry.kind;
                let display = &entry.display;
                let default = if entry.default {quote!{#[default]}} else {quote!{}};

                quote! {
                    #[#default]
                    #[strum(to_string = #display)]
                    #kind,
                }
            });

            let conversions = definition.entries.iter().filter_map(|entry| {
                let kind = &entry.kind;
                let error_type = entry.error_type.as_ref()?;
                let message = entry.message.as_ref();

                let message = match message {
                    Some(message) => quote! {
                        Some(#message.to_string())
                    },
                    None => quote! {
                        None
                    },
                };

                Some(quote! {
                    impl From<#error_type> for #name {
                        fn from(value: #error_type) -> Self {
                            Self {
                                kind: #kind_name::#kind,
                                message: #message,
                                caused_by: Some(Box::new(value)),
                            }
                        }
                    }
                })
            });

            let expanded = quote! {
                #[derive(Default, Debug)]
                #visibility struct #name {
                    kind: #kind_name,
                    message: Option<String>,
                    caused_by: Option<Box<dyn std::error::Error>>,
                }

                #[derive(Debug, Default, toolbox::errors::StrumDisplay)]
                #visibility enum #kind_name {
                    #(#variants)*
                }

                impl #name {
                    pub fn new(kind: #kind_name) -> Self {
                        Self {
                            kind,
                            message: None,
                            caused_by: None,
                        }
                    }

                    pub fn new_full(
                        kind: ErrorKind,
                        msg: String,
                        cause: Box<dyn std::error::Error>,
                    ) -> Self {
                        Self {
                            kind,
                            message: Some(msg),
                            caused_by: Some(cause),
                        }
                    }

                    pub fn because<M: ToString>(mut self, msg: M) -> Self {
                        self.message = Some(msg.to_string());
                        self
                    }

                    pub fn caused_by<E: std::error::Error + 'static>(
                        mut self,
                        error: E,
                    ) -> Self {
                        self.caused_by = Some(Box::new(error));
                        self
                    }

                    pub fn causes(self, error: Self) -> Self {
                        error.caused_by(self)
                    }
                }

                impl std::fmt::Display for #name {
                    fn fmt(
                        &self,
                        f: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        if let Some(cause) = &self.caused_by {
                            write!(f, "[{cause}] ")?;
                        }

                        write!(f, "{}", self.kind)?;

                        if let Some(message) = &self.message {
                            write!(f, ": {message}")?;
                        }

                        Ok(())
                    }
                }

                impl std::error::Error for #name {
                    fn source(
                        &self,
                    ) -> Option<&(dyn std::error::Error + 'static)> {
                        self.caused_by.as_ref().map(|e| e.as_ref())
                    }
                }

                #(#conversions)*

                #visibility type #result<T> = ::core::result::Result<T, #name>;

                #visibility trait #generic_name<T>{
                    fn g_err(self) -> #result<T>;
                }

                impl<T, E: Into<#name>> #generic_name<T> for Result<T, E>{
                    fn g_err(self) -> #result<T> {
                        self.map_err(Into::into)
                    }
                }
            };

            expanded.into()
        }
    }
}